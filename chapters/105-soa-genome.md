# GA-105 — SOA 2.5: Akashic Genome

Retain twelve generated sources, compiled executables and canonical stdout representations from GA104, plus rustc -vV output and a manifest binding all GA104 receipt fields. The stdout representation is reconstructed from observed counts and checked against the original stdout hash. Compiler version text is checked before and after the generation, not a compiler binary fingerprint. A caller-retained SHA256 manifest digest is required for read-only restoration. Restoration checks every retained artifact and regenerates source and reference counts; it never executes archived binaries. CI produces an archive and uploads it as an Actions artifact for 30 days. This is one generation, not an independently retained multi-generation registry. A substituted archive and substituted expected digest can defeat the trust boundary. No OS sandbox or independent custody established.

## Seed poem
Inheritance preserves evidence.

Every generation remembers its compiled ancestry.

The sun evolves while its descendants conserve original truth.

.dlw
