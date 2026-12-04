// SOA-I13-003: bounded data-only invocation source generation.
export const fields=["a1","a2","a3","o1","o2","o3","intent","archive","highwater","cv","prior","next","used","debt"];
export function invocation(core,values){
 if(!Array.isArray(values)||values.length!==14||values.some((v,i)=>!Number.isSafeInteger(v)||(i<10||i===12?![-1,0,1].includes(v):v<0||v>1025)))throw Error("Invalid bounded evidence");
 if(typeof core!=="string"||core.length>16384)throw Error("Invalid trusted core");
 return core+"\nI SOA_RESULT <- anton("+values.join(",")+")\n";
}
export function capsule(values){return fields.map((k,i)=>[k,values[i]]);}
