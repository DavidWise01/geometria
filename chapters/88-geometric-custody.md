# GA-088 — The Architecture of Geometric Custody

Retain GA-087's nine-bit representative and adaptive identity bits. Define GA88 as four ASCII bytes (format/version), followed by big-endian u32 record count and logical bit length, MSB-first packed payload with zero low padding, and 32 SHA-256 bytes over the header and payload. Maximum 65536 records. Verify exact frame length, count/bit bounds, digest, padding and strict reconstruction. For all 1728 cells, 18840 logical bits = 2355 payload bytes; total frame 2399 bytes. Comparable fixed 11-bit payload 2376 bytes, same framing 2420 bytes. The digest detects corruption against a fixed commitment; replacing payload and digest together is not prevented. Browser uses Web Crypto; Rust uses the existing sha2 dependency. No independent custody or browser/native byte parity established. Simulation only.

## Seed poem · 3 / 6 / 9

Custody preserves evidence.

Canonical frames bind geometry to integrity.

Every reconstructed identity retains evidence without claiming independent authority.

.dlw
