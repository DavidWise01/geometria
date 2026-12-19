// GA-009 R2. All state changes on rising edges. Signed Q4.28 orbit datapaths.
module orbit_lane(
    input logic clk, reset, load, iterate,
    input logic signed [31:0] u, v, a, b,
    input logic [6:0] k,
    output logic signed [31:0] re, im,
    output logic [6:0] steps,
    output logic escaped
);
    wire signed [63:0] rr = re * re;
    wire signed [63:0] ii = im * im;
    wire signed [63:0] ri = re * im;
    wire [64:0] radius2 = {1'b0, rr} + {1'b0, ii};
    // When radius <= 2, the next state is in [-6,6] on each component.
    wire signed [63:0] next_re = ((rr - ii) >>> 28) + {{32{a[31]}},a};
    wire signed [63:0] next_im = (ri >>> 27) + {{32{b[31]}},b};
    always_ff @(posedge clk) begin
        if (reset || load) begin
            re <= reset ? 0 : u;
            im <= reset ? 0 : v;
            steps <= 0;
            escaped <= 0;
        end else if (iterate && !escaped) begin
            if (radius2 > (65'd4 << 56)) escaped <= 1;
            else if (k < 96) begin
                re <= next_re[31:0];
                im <= next_im[31:0];
                steps <= k + 1'b1;
            end
        end
    end
endmodule

module hotel(
    input logic clk, reset, start,
    input logic signed [31:0] a, b, u, v,
    input logic [3:0] n,
    input logic [8:0] degrees,
    input logic signed [9:0] delta,
    input logic read_en,
    input logic [9:0] room,
    output logic read_valid,
    output logic [383:0] read_data,
    output logic busy, done, refused,
    output logic [10:0] count,
    output logic [6:0] edge_no,
    output logic signed [31:0] ar, ai, br, bi,
    output logic [6:0] ka, kb,
    output logic ea, eb,
    output logic signed [17:0] x, y, z,
    output logic [161:0] basis
);
    logic signed [31:0] cr, ci, seed_r, seed_i;
    logic [3:0] index_n;
    logic [8:0] time_deg;
    logic signed [9:0] offset_deg;
    logic signed [17:0] sine [0:359];
    initial $readmemh("sine.hex",sine);
    logic [383:0] rooms [0:1023];
    wire signed [63:0] aa = a * a;
    wire signed [63:0] bb = b * b;
    wire [64:0] c2 = {1'b0,aa} + {1'b0,bb};
    localparam signed [31:0] TWO = 32'sd536870912;
    wire legal = c2 <= (65'd4 << 56) && u >= -TWO && u <= TWO &&
                 v >= -TWO && v <= TWO && n >= 1 && n <= 8 &&
                 degrees <= 360 && delta >= -180 && delta <= 180;
    wire accept = start && !busy && count < 1024 && legal && !reset;
    wire iterate = busy && edge_no <= 97;
    wire [6:0] k = edge_no - 7'd1;
    orbit_lane A(clk,reset,accept,iterate,32'sd0,32'sd0,cr,ci,k,ar,ai,ka,ea);
    orbit_lane B(clk,reset,accept,iterate,u,v,cr,ci,k,br,bi,kb,eb);

    // F(n+1)-F(n), indices 1..8. Add a whole turn before unsigned modulus.
    logic [3:0] rate;
    always_comb begin
        case (index_n)
            2,3: rate=1;
            4: rate=2;
            5: rate=3;
            6: rate=5;
            7: rate=8;
            8: rate=13;
            default: rate=0;
        endcase
    end
    wire [13:0] phase = (rate*time_deg + 14'd360 + {{4{offset_deg[9]}},offset_deg}) % 14'd360;
    function automatic signed [17:0] pin(input logic [6:0] steps);
        logic [23:0] value;
        begin
            value = ({1'b0,steps,16'b0} + 24'd48) / 24'd96;
            pin = value[17:0];
        end
    endfunction
    function automatic signed [17:0] mul(input logic signed [17:0] v0,
                                          input logic signed [17:0] coeff);
        logic signed [35:0] prod;
        begin
            prod = v0 * coeff;
            mul = prod[33:16];
        end
    endfunction
    // Signed Q2.16. Each vector is packed most significant component first.
    wire [53:0] rho = {mul(x,-18'sd46341),mul(y,18'sd46341),18'd0};
    wire [53:0] lambda = {mul(x,-18'sd26755),mul(y,-18'sd26755),mul(z,18'sd53510)};
    wire [53:0] center = {mul(x,18'sd37837),mul(y,18'sd37837),mul(z,18'sd37837)};
    assign basis = {rho,lambda,center};
    wire [383:0] record = {1'b0,cr,ci,seed_r,seed_i,index_n,time_deg,offset_deg,
                           ea,eb,ka,kb,x,y,z,basis};
    wire [9:0] addr = count[9:0] - 10'd1 - room;

    always_ff @(posedge clk) begin
        if (reset) begin
            busy<=0; done<=0; refused<=0; edge_no<=0; count<=0;
            x<=0; y<=0; z<=0; read_valid<=0; read_data<=0;
            cr<=0; ci<=0; seed_r<=0; seed_i<=0;
            index_n<=0; time_deg<=0; offset_deg<=0;
        end else begin
            done <= 0;
            refused <= start && !accept;
            // Reads see the population before this edge, including on commit.
            read_valid <= read_en && {1'b0,room}<count;
            if (read_en && {1'b0,room}<count) read_data <= rooms[addr];
            else read_data <= 0;
            if (accept) begin
                cr<=a; ci<=b; seed_r<=u; seed_i<=v;
                index_n<=n; time_deg<=degrees; offset_deg<=delta;
                x<=0; y<=0; z<=0;
                busy<=1; edge_no<=1;
            end else if (busy) begin
                edge_no <= edge_no+1'b1;
                if (edge_no==1) z<=sine[phase[8:0]];
                if (edge_no==98) begin
                    x<=pin(ka);
                    y<=pin(kb);
                end
                if (edge_no==99) begin
                    rooms[count[9:0]]<=record;
                    count<=count+1'b1;
                    busy<=0;
                    done<=1;
                end
            end
        end
    end
endmodule
