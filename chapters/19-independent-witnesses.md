# GA-019 — The Architecture of Independent Witnesses

Python hashlib generates six frozen receipts over ticks 0, 1, 9, 360, 1000000 and 2^64−1. Rust sha2 and JavaScript Web Crypto compare each digest against this fixture. JavaScript uses BigInt to retain the full unsigned 64-bit boundary. The same domain and 53-byte encoding from GA-018 remain unchanged.

Coordinated mutation and rehashing fails against the original trusted head but succeeds against a replacement head. Algorithmic agreement is not independent custody. The browser chamber verifies fixtures, not arbitrary imported histories. External anchoring remains outstanding.

Witnesses preserve evidence.
Complementary implementations confront one canonical observation.
Independent computations converge without manufacturing independent custody of history.

.dlw