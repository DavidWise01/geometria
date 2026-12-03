# GA-094 — The Architecture of Witness Sovereignty

Freeze ordered enrollment E=SHA256(ASCII GA94E || three raw Ed25519 public keys). Sign ASCII GA94S || E || C || R || role byte (0,1,2), where C is the retained GA92 commitment and R is a 32-byte challenge. Native Rust/OpenSSL tests reject mutated context, role swaps and substituted enrollment. Browser persists the ordered demonstration key pairs and enrollment commitment in IndexedDB, and persists a new random challenge and commitment before signing. Reopen reads and verifies enrollment and challenge; responses from a different challenge fail. The browser is a single custody environment and can be externally replaced; separate retention and authentication of E and C remain necessary. This is challenge binding, not one-time consumption: valid responses can be verified repeatedly for the same challenge. No independent custody or full GA92 historical audit established. Simulation only.

## Seed poem · 3 / 6 / 9

Sovereignty preserves provenance.

Distinct witnesses bind each historical challenge.

Every authenticated response retains its original enrollment and occasion.

.dlw
