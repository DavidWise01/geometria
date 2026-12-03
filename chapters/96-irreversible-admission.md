# GA-096 — The Architecture of Irreversible Admission

Bind each GA95 consumed challenge to SHA256(GA96 || predecessor || enrollment || historical commitment || challenge). Genesis is 32 zero bytes. Retain all three GA94 signatures and verify each historical record, uniqueness and digest chain on load. A checkpoint is a separately retained enrollment, record count and prefix digest. Browser consumption requires an explicitly supplied checkpoint and compares it before transactional revision-checked admission. Export the new checkpoint and retain it separately. A stale checkpoint protects only its prefix. Native Rust/OpenSSL checks the same chain and signatures. Separate namespace, no automatic migration. External checkpoint authentication, physical irreversibility and independent custody remain unestablished.

## Seed poem · 3 / 6 / 9

Admission preserves ancestry.

Retained commitments witness every consumed challenge.

History resists reversal when independent evidence preserves its frontier.

.dlw
