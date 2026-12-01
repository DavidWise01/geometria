# GA-020 — The Architecture of Ancestral Custody

A read-only verifier accepts canonical GA018 receipt rows and a separately supplied expected head. Each row consists of sequence, tick and lowercase hexadecimal digest separated by single spaces. Unsigned integers use canonical decimal with no leading zeroes. The verifier limits input to 131072 bytes and 1024 records, reconstructs every digest, checks strict tick ordering, and compares the reconstructed head against the supplied commitment. Empty history is admitted only against the zero genesis head.

The browser and native Rust use the same text format; JSON import from GA-018 is not yet implemented. The supplied commitment is not automatically authenticated. A matching head establishes consistency relative to that commitment, not external custody or physical immutability. The verifier never repairs or modifies imported records.

Custody preserves evidence.
Complementary witnesses confront one ancestral commitment.
Independent commitments expose rewritten histories without rewriting their evidence.

.dlw