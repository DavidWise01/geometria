# GA-092 — The Architecture of Transactional Witnesses

Retain GA89 receipt commitments. Each witness is SHA-256 over ASCII GA92, predecessor digest, successor digest and 16-byte transaction identity. Browser uses a separate IndexedDB namespace with snapshot and witness registry written together in one readwrite transaction. Candidate witness generation and validation precede the transaction; exact starting snapshot and witness registry comparison occurs inside it. Export the intended witness before submission for separate retention. A lost acknowledgment can be reconciled read-only against the stored receipt and registry. Duplicate transaction identifiers and stale predecessor candidates reject. A matching witness proves consistency with the retained intent, not independent authentication. Missing witness is not proof of noncommitment after external deletion or rollback. Native tests exercise an in-memory reference registry, not browser durability. No automatic migration from GA91. Simulation only.

## Seed poem · 3 / 6 / 9

Witnesses preserve succession.

Interrupted acknowledgments require exact historical reconciliation.

Every committed successor retains evidence beyond its interrupted acknowledgment.

.dlw
