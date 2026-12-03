# GA-113 — Diodic Admission

Persistent one-use challenge registry: SOA113 domain, enrolled key commitment, count, 137-byte entries and SHA256 trailer. Requires externally retained exact snapshot hash. Exclusive directory lock serializes cooperating writers; create-new pending file, sync, rename and directory sync publish the new snapshot. Crash remnants fail closed; ambiguous post-rename failures require external reconciliation. Restored records retain receipt and challenge, not original signatures, and do not independently replay historical semantics. No independent custody or crash-power-loss qualification. Tests reopen storage, reject replay, stale checkpoints, corruption and existing locks. Browser is symbolic.

.dlw
