from pathlib import Path
import sys
p=Path(sys.argv[1])/'src/compiler/wasm.rs'
s=p.read_text()
old="u32_leb((4 + program.globals.len() * 3 + usize::from(anton.is_some()) + usize::from(learn.is_some()) + usize::from(sovereign.is_some()) + usize::from(cosmos.is_some()) + usize::from(universe.is_some()) + usize::from(temporal.is_some()) + usize::from(environmental.is_some()) + usize::from(adaptive.is_some()) + usize::from(heldout.is_some()) + usize::from(embassy.is_some()) + usize::from(diode.is_some()) + usize::from(interaction.is_some()) + usize::from(relation.is_some())) as u32, &mut payload);"
new="let embassy_gate = program.functions.iter().position(|f| f.name == \"embassy_gate\" && f.params.len() == 6);\n    u32_leb((4 + program.globals.len() * 3 + usize::from(anton.is_some()) + usize::from(learn.is_some()) + usize::from(sovereign.is_some()) + usize::from(cosmos.is_some()) + usize::from(universe.is_some()) + usize::from(temporal.is_some()) + usize::from(environmental.is_some()) + usize::from(adaptive.is_some()) + usize::from(heldout.is_some()) + usize::from(embassy.is_some()) + usize::from(diode.is_some()) + usize::from(interaction.is_some()) + usize::from(relation.is_some()) + usize::from(embassy_gate.is_some())) as u32, &mut payload);\n    if let Some(fid) = embassy_gate {\n        string(\"soa.embassy_gate\", &mut payload);\n        payload.push(0x00);\n        u32_leb((fid + 2) as u32, &mut payload);\n    }"
assert s.count(old)==1
p.write_text(s.replace(old,new))
