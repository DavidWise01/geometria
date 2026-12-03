# GA-087 — The Architecture of Geometric Reconstruction

Use GA-086's canonical representatives (a,b), with a=0..24 and b=0..18. Encode each representative as the nine-bit integer 19*a+b, MSB first. Append a major reflection bit only if 0<a<24, then a minor bit only if 0<b<18. The decoder derives the payload width from the representative. Reject reserved representatives 475..511, truncated records, nonbinary symbols, and trailing bits after the caller-supplied record count. Preserve sequence and multiplicity. For a complete ordered lattice the adaptive identity payload is 3288 bits, and total stream size is 18840 bits, versus 19008 bits for an 11-bit fixed cell ID. The 168-bit saving excludes framing and integrity overhead; no claim of compression for arbitrary populations. The record count is external framing, not authenticated. Bit corruption may produce another valid stream; decoding is not integrity verification. Simulation only.

## Seed poem · 3 / 6 / 9

Reconstruction preserves identity.

Canonical witnesses eliminate redundant reflection symbols.

Every compressed history retains sufficient evidence for exact reconstruction.

.dlw
