# GA-018 — The Architecture of Temporal Memory

A receipt is SHA-256 of the ASCII domain GA018 followed by the previous 32-byte digest, sequence u64 big-endian, and simulation tick u64 big-endian. Genesis is 32 zero bytes. Sequence starts at one; ticks strictly increase after the first observation. The bounded register admits at most 1024 receipts. The observation is a tick of the fixed GA-017 reference trajectory (initial Bloch z=0.4, omega=2, gamma=0.3, time=tick/10), not arbitrary state bytes. Replay reconstructs the reference trajectory from these ticks; digest verification is independent of platform floating point. An exported head must be independently trusted to detect full-chain replacement or truncation. Browser memory is session-only. No physical immutability or external custody is claimed.

Past retains evidence.
Present admits one witnessed temporal successor.
Future inherits every receipt without rewriting its ancestry.

.dlw