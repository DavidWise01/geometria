from pathlib import Path
import sys
p=Path(sys.argv[1])/'src/compiler/wasm.rs'
s=p.read_text()
old='u32_leb((4 + program.globals.len() * 3 + usize::from(anton.is_some()) + usize::from(learn.is_some()) + usize::from(sovereign.is_some()) + usize::from(cosmos.is_some()) + usize::from(universe.is_some()) + usize::from(temporal.is_some())) as u32, &mut payload);'
new='''let environmental = program.functions.iter().position(|f| f.name == "environmental" && f.params.len() == 7);
    u32_leb((4 + program.globals.len() * 3 + usize::from(anton.is_some()) + usize::from(learn.is_some()) + usize::from(sovereign.is_some()) + usize::from(cosmos.is_some()) + usize::from(universe.is_some()) + usize::from(temporal.is_some()) + usize::from(environmental.is_some())) as u32, &mut payload);
    if let Some(fid) = environmental {
        string("soa.environmental", &mut payload);
        payload.push(0x00);
        u32_leb((fid + 2) as u32, &mut payload);
    }'''
assert s.count(old)==1
p.write_text(s.replace(old,new))
