# GA-114 — Temporal Finality

Retain a create-new signed intent containing the exact old snapshot hash, enrollment, proposed next snapshot, three DER public keys and three signatures. Reconciliation validates the caller-held intent digest, predecessor snapshot reconstruction and original signatures. Exact current snapshot matches classify BEFORE or COMMITTED; partial pending files, locks on the old state and unknown snapshots hold. No automatic retry or lock removal. COMMITTED means observed matching bytes, not proof of power-loss durability. This is an opt-in wrapper around GA113; it does not force every GA113 caller to retain intents. Earlier historical signatures remain absent. Tests simulate interruption and lost acknowledgment, not actual process termination. Browser symbolic.

.dlw
