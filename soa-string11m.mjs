export const architecture="{{ (1 [2 (3 [4] (5 [(6)] (7 [8 (9) [10 {11 } ] ] ) ) ) ] ) }}";
export const recursive="{{ a = b = [[ c = b = (( c = a {{ = c = [[ a = = (( b = = )) ]] }} )) ]] }} ^{{n}}^{{n}}";
export const operators=Object.freeze(['--&--','--@--','--#--','--`~`--']);
export function parse(source){
 if(typeof source!=='string'||source.length>1024)throw Error('bound');
 const s=source.replace(/\s/g,'');const tokens=s.match(/\{\{|\}\}|[()\[\]{}]|\d+/g)||[];
 if(tokens.join('')!==s)throw Error('token');
 const stack=[],nodes=[],edges=[],boundaries=[];const close={'{{':'}}','(' : ')','[':']','{':'}'};
 for(const t of tokens){
 if(Object.hasOwn(close,t)){if(stack.length>=16)throw Error('depth');const b={kind:t,parent:stack.at(-1)?.index??null,index:boundaries.length,node:null};boundaries.push(b);stack.push(b);}
 else if(Object.values(close).includes(t)){if(!stack.length||close[stack.pop().kind]!==t)throw Error('balance');}
 else{const n=Number(t);if(!stack.length||n!==nodes.length+1||n>11||stack.at(-1).node!==null)throw Error('index');const parent=stack.slice(0,-1).reverse().find(b=>b.node!==null)?.node??null;stack.at(-1).node=n;nodes.push(n);if(parent!==null)edges.push([parent,n]);}
 }
 if(stack.length||nodes.length!==11||s!==architecture.replace(/\s/g,''))throw Error('architecture');
 return {nodes,edges,boundaries};
}
export function interact(state,operator,a,b){
 if(!Array.isArray(state)||state.length!==11||Array.from(state).some(x=>!Number.isSafeInteger(x)||x<0||x>1024)||!Number.isInteger(a)||!Number.isInteger(b)||a<1||b>11||a>=b||!operators.includes(operator))throw Error('input');
 const out=state.slice();const x=a-1,y=b-1;
 if(operator===operators[0]){if(out[x]>0&&out[y]<1024){out[x]--;out[y]++;}}
 if(operator===operators[1]){const d=Math.trunc((out[x]-out[y])/2);out[x]-=d;out[y]+=d;}
 if(operator===operators[2]){[out[x],out[y]]=[out[y],out[x]];}
 if(operator===operators[3]){const sum=out[x]+out[y];if(sum<=1024){out[x]=sum;out[y]=0;}else{out[x]=Math.floor(sum/2);out[y]=sum-out[x];}}
 if(out.reduce((s,x)=>s+x,0)!==state.reduce((s,x)=>s+x,0))throw Error('conservation');
 return out;
}
