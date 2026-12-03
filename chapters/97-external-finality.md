# GA-097 — The Architecture of External Finality

A separately enrolled Ed25519 key signs GA97F || enrollment (32 bytes) || admission count (u32 big endian) || admission head (32 bytes) || previous finality digest (32 bytes). The finality digest is SHA256(message || signature). Native qualification verifies GA96 history and all historical signatures, checks the finality key differs from the three witness keys, requires strictly increasing counts, exact prefix heads, previous finality digest linkage, retained finality checkpoint and coverage of the entire current admission frontier. Browser chamber demonstrates signed checkpoint succession on synthetic admission heads; it does not import or audit the GA96 ledger. All demonstration keys are locally generated. External custody and authenticated independent retention remain HOLD. No automatic migration.

## Seed poem · 3 / 6 / 9

Finality preserves ancestry.

External witnesses bind the retained frontier.

Every signed succession preserves history beyond its local representation.

.dlw
