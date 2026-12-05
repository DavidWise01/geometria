import {open,readdir} from 'node:fs/promises';
import {join} from 'node:path';
import {embassy} from './soa-string11m-native-embassy.mjs';
import {reconstruct,verify} from './soa-string11m-hegemonic.mjs';
export async function inspect(f,bytes,registry,out){
 const args=[registry,f.keys.map(k=>Uint8Array.from(Buffer.from(k,'hex'))),bytes,f.module,f.capsule,f.checkpoint,f.frontier];
 const m=await embassy(registry,args[1],f.capsule,f.checkpoint,f.frontier,bytes,f.module);
 const names=await readdir(registry),receipts=await readdir(out);
 if(names.length===0&&receipts.length===0){await m.verify(0,m.seed);return 'UNCONSUMED';}
 const p=await reconstruct(...args,1,f.head,f.challenge);
 if(receipts.length===0)return 'CONSUMED_WITHOUT_RECEIPT';
 if(receipts.length!==1||receipts[0]!=='execution.json')throw Error('receipt inventory');
 const h=await open(join(out,'execution.json'),'r');let raw;
 try{const b=Buffer.alloc(16385);let n=0;while(n<b.length){const z=await h.read(b,n,b.length-n,n);if(!z.bytesRead)break;n+=z.bytesRead;}if(n>16384)throw Error('receipt size');raw=b.subarray(0,n).toString('utf8');}finally{await h.close();}
 let record;try{record=JSON.parse(raw);}catch{return 'RECEIPT_FRAGMENT_HOLD';}
 if(JSON.stringify(record)!==raw)throw Error('canonical receipt');
 await verify(p,record,Uint8Array.from(Buffer.from(f.signer,'hex')),f.anchor);
 return 'READABLE_SIGNED_RECEIPT';
}
export async function execute(f,bytes,registry,out,boundary){
 const keys=f.keys.map(k=>Uint8Array.from(Buffer.from(k,'hex'))),m=await embassy(registry,keys,f.capsule,f.checkpoint,f.frontier,bytes,f.module);
 if(await inspect(f,bytes,registry,out)!=='UNCONSUMED')throw Error('not unconsumed');
 await boundary('before-consume');
 const v=await m.consume(0,m.seed,f.record);if(v.head!==f.head)throw Error('head');
 await boundary('consumed');
 const p=await reconstruct(registry,keys,bytes,f.module,f.capsule,f.checkpoint,f.frontier,1,f.head,f.challenge);
 await verify(p,f.receipt,Uint8Array.from(Buffer.from(f.signer,'hex')),f.anchor);
 const raw=JSON.stringify(f.receipt),h=await open(join(out,'execution.json'),'wx');
 try{await boundary('receipt-created');const split=Math.floor(raw.length/2);await h.writeFile(raw.slice(0,split));await boundary('receipt-partial');await h.writeFile(raw.slice(split));await boundary('receipt-written');await h.sync();await boundary('receipt-file-synced');}finally{await h.close();}
 const d=await open(out,'r');try{await d.sync();}finally{await d.close();}
 await boundary('receipt-directory-synced');
 return inspect(f,bytes,registry,out);
}
