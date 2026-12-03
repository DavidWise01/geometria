# GA-089 — The Architecture of Temporal Custody

Retain GA88 canonical binary frames. Each receipt commits SHA-256 over ASCII GA89, big-endian u32 tick, 32-byte preceding receipt digest, big-endian u32 frame length and exact GA88 bytes. Genesis preceding digest is zero. Ticks start at one, must be consecutive, and stop at 1024 records. Every append verifies existing ancestry and the new frame before mutation. Duplicate/backward/skipped ticks reject; repeated identical observations at distinct ticks are allowed. Audit validates every frame and receipt. A separately retained checkpoint binds a prefix count and digest, allowing valid suffix extensions and rejecting truncation or rewritten prefixes. A valid alternative chain paired with a replaced checkpoint remains accepted. The browser uses an in-memory ledger and exports JSON; persistence, atomic concurrency, signed custody and browser/native parity are not established. Simulation only.

## Seed poem · 3 / 6 / 9

Ancestry preserves succession.

Every receipt retains its preceding commitment.

The future appends evidence without silently rewriting historical ancestry.

.dlw
