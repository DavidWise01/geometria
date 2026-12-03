# GA-093 — The Architecture of Independent Witnesses

Three enrolled Ed25519 public keys authenticate a domain-separated message GA93 || expected GA92 witness digest (32 bytes). The verifier requires three distinct enrolled raw public keys, exactly three signatures in enrollment order and equality to the caller-retained digest. Enrollment and retained digest must be obtained independently of the candidate signatures. Browser generates demonstration keys in one process; it does not establish independently controlled custody. Native Rust qualification uses OpenSSL CLI Ed25519 verification, supplied by the Ubuntu runner, rather than a new Rust dependency. The native tests use ephemeral keys and actual signatures; no browser/native parity or real custody is established. The verifier signs a commitment, not a complete independent audit of GA92 ancestry. A matching quorum cannot protect against replacement of all trusted enrollment and checkpoint inputs.

## Seed poem · 3 / 6 / 9

Witnesses preserve independence.

Distinct keys authenticate one retained commitment.

Every sovereign witness retains provenance beyond mere repeated agreement.

.dlw
