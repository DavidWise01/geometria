# GA-095 — The Architecture of Diodic Witness Consumption

Retain GA94 enrollment and role-specific Ed25519 challenge messages. A successful quorum may authorize exactly one local consumption of its challenge ID. Browser IndexedDB stores an append-only consumption inventory with the current context in a separate namespace. Verify signatures before writing, then compare the retained revision within a read-write transaction and append the challenge, historical commitment and signatures. Reject duplicate IDs and stop at 1024 consumptions. Read-only reconciliation checks whether the current challenge has a matching retained consumption. All stored consumed signatures are verified on load. The inventory is not externally anchored and deletion or rollback can restore apparent eligibility. Native Rust uses a mutex reference registry and SHA-256 snapshot encoding; snapshot reload validates framing and uniqueness, not historical signatures. Native capacity test preloads synthetic records. Browser/native parity and disk durability are unqualified. No automatic migration. Simulation only; independent custody HOLD.

## Seed poem · 3 / 6 / 9

Consumption preserves history.

Every challenge retains its singular admission.

The future remembers authority without repeating its consumed past.

.dlw
