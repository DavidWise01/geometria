# GA-090 — The Architecture of Persistent Ancestry

Retain GA89 receipts and the 1024-record ceiling. Native snapshot GA90 uses ASCII magic, big-endian count, then each receipt's tick, predecessor, frame length, frame and digest. Restore requires exact consumption, bounded counts and frame lengths, valid history, and optional retained prefix checkpoint. Tests simulate restart through serialization/deserialization and reject every truncated byte prefix of a nine-receipt snapshot. They do not establish OS crash durability.

Browser persistence uses one localStorage key containing JSON receipt history and checkpoint, verifies on reload before enabling writes, and replaces the entire snapshot only after the candidate passes audit. A failed storage operation leaves the prior in-memory history unchanged and enters HOLD. Browser snapshots are not byte-equivalent to native binary snapshots. Missing storage is treated as uninitialized and requires explicit genesis creation; corrupted storage enters HOLD without reset. The browser supports import of an independently retained checkpoint as JSON {n,hash}; imported checkpoints are not authenticated merely by import. The browser checks the last observed storage value before each write; this is not atomic cross-tab compare-and-swap. Local storage may be externally replaced, cleared or rolled back, and quota may be reached before 1024 full frames. No independent custody or durable crash recovery is claimed. Simulation only.

## Seed poem · 3 / 6 / 9

Persistence preserves ancestry.

Restored witnesses verify every historical commitment.

Every interrupted history retains evidence before admitting future succession.

.dlw
