#include "Vhotel.h"
#include "verilated_vcd_c.h"
#include <cstdint>
#include <iostream>
#include <sstream>
#include <iomanip>
#include <fstream>
#include <stdexcept>
#include <vector>
using namespace std;

static uint64_t edges=0, checks=0;
static int32_t signed18(uint32_t a){return a>=131072 ? int32_t(a)-262144 : int32_t(a);}
static void check(bool ok,const char* message){
    ++checks;
    if (!ok) throw runtime_error(string(message)+" @ edge "+to_string(edges));
}
template<class T> string hexwords(const T& bus,int n){
    ostringstream s;
    for(int i=n-1;i>=0;i--) s<<hex<<setfill('0')<<setw(8)<<bus[i];
    return s.str();
}
int main(int argc,char**argv){
    Verilated::commandArgs(argc,argv);
    Verilated::traceEverOn(true);
    Vhotel h;
    VerilatedVcdC trace;
    h.trace(&trace,2);
    trace.open("boot.vcd");
    ofstream rows("rtl.tsv"), packets("ram.hex");
    ifstream inputs("stimulus.txt");
    if(!rows||!packets||!inputs) return 2;
    auto tick=[&](){
        for(unsigned level=0;level<2;level++){
            h.clk=level;h.eval();
            if(edges<102) trace.dump(2*edges+level);
        }
        if(++edges==102)trace.close();
    };
    auto reset=[&](){
        h.reset=1;h.start=0;h.read_en=0;tick();h.reset=0;
        check(!h.busy&&!h.done&&!h.count&&!h.read_valid&&!h.refused&&!h.edge_no,"reset");
    };
    reset();
    int32_t a,b,u,v,n,t,d;
    int i=0;
    while(inputs>>a>>b>>u>>v>>n>>t>>d){
        h.a=a;h.b=b;h.u=u;h.v=v;h.n=n;h.degrees=t;h.delta=d&1023;
        h.read_en=0;
        for(int e=1;e<=100;e++){
            h.start=e==1||e==40;
            if(e==2){h.a=0;h.b=0;h.u=0;h.v=0;h.n=1;h.degrees=0;h.delta=0;}
            h.read_en=e==100;h.room=0;tick();
            check(h.edge_no==e && h.busy==(e!=100) && h.done==(e==100),"timing");
            check(h.refused==(e==40),"busy refusal");
            check(h.count==i+(e==100),"atomic commit");
            check(h.read_valid==(e==100&&i!=0),"pre-commit validity");
            rows<<i<<' '<<e<<' '<<int32_t(h.ar)<<' '<<int32_t(h.ai)<<' '
                <<int32_t(h.br)<<' '<<int32_t(h.bi)<<' '<<int(h.ka)<<' '<<int(h.kb)<<' '
                <<int(h.ea)<<' '<<int(h.eb)<<' '<<signed18(h.x)<<' '<<signed18(h.y)<<' '
                <<signed18(h.z)<<' '<<hexwords(h.basis,6)<<'\n';
        }
        if(i) packets<<hexwords(h.read_data,12)<<'\n';
        ++i;
    }
    check(i==1024,"vector count");
    h.start=1;h.n=1;h.read_en=0;tick();
    check(h.refused&&!h.done&&!h.busy&&h.count==1024,"full");
    h.start=0;h.read_en=1;
    for(int j=0;j<i;j++){
        h.room=j;tick();check(h.read_valid&&!h.refused,"room read");
        packets<<hexwords(h.read_data,12)<<'\n';
    }
    reset();
    h.read_en=1;h.room=0;tick();
    check(!h.read_valid&&hexwords(h.read_data,12)==string(96,'0'),"stale room");
    h.start=1;h.read_en=0;
    for(int test=0;test<8;test++){
        h.a=0;h.b=0;h.u=0;h.v=0;h.delta=0;h.n=3;h.degrees=60;
        switch(test){
            case 0:h.n=0;break;
            case 1:h.n=9;break;
            case 2:h.degrees=361;break;
            case 3:h.delta=181;break;
            case 4:h.delta=(-181)&1023;break;
            case 5:h.u=536870913;break;
            case 6:h.v=-536870913;break;
            case 7:h.a=536870912;h.b=1;break;
        }
        tick();check(h.refused&&!h.busy&&!h.done&&!h.count,"invalid input");
    }
    for(int cut=1;cut<=99;cut++){
        h.a=0;h.b=0;h.start=1;tick();h.start=0;
        for(int e=1;e<cut;e++)tick();
        check(h.busy&&h.count==0,"premature write");
        reset();
    }
    h.final();
    cout<<"{\"edges\":"<<edges<<",\"controlChecks\":"<<checks<<"}\n";
}
