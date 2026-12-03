# GA-102 — SOA 2.2: Self-Refining Engine

Persistent browser strategy records use localStorage and a shared canonical SOA2 binary representation: magic 4 bytes, count u32 BE, 10 bytes per proposal (workload, width, bits u32, baseline u32), SHA256 trailer. Native Rust restores and independently regenerates the three frozen workload proposals. Browser regenerates the same proposals and checks the digest before appending. Export binary for independent qualification. Source proposal is a typed Rust constant, not compiled or executed. LocalStorage comparison is not atomic across tabs; external rollback protection and actual browser/native parity are unverified. Native snapshot restoration is not disk persistence. Stop at 1024. No source rewriting.

## Seed poem

Memory preserves discoveries.

Every proposal retains its measured ancestry.

The sun remembers improvements without rewriting its original foundation.

.dlw