# GA-091 — The Architecture of Atomic Succession

Reuse GA90 receipt ancestry and snapshot validation. The browser stores its complete canonical JSON snapshot in a single IndexedDB object store entry. Prepare and cryptographically audit the candidate outside the transaction; then compare the exact starting snapshot and write in one readwrite transaction, with no asynchronous cryptographic gaps inside that transaction. Success is reported only on transaction completion. Stale writers and explicit aborts reject without replacing the committed entry. A competing-writer test uses two transactions from one starting snapshot; one succeeds and one rejects. Genesis is explicit and uses the same compare-and-set boundary. This is a separate storage namespace, not automatic GA90 migration. Native Rust tests use a mutex-protected in-memory reference model, not IndexedDB or disk crash durability. No independent authentication, physical durability, or browser execution parity is claimed.

## Seed poem · 3 / 6 / 9

Succession preserves ancestry.

Competing witnesses respect one committed predecessor.

Every atomic boundary admits continuity without silently replacing history.

.dlw
