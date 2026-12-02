# GA-085 — The Architecture of Geometric Invariants

The angular observation grid is Z_48 x Z_36. Its selected symmetry group D_48 x D_36 has 6912 elements. Represent a cell action by (s,t,e,f), with signs +/-1 and intercepts modulo 48,36: (i,j) -> (e*i+s,f*j+t). This intercept convention differs by one cell from GA-084's angular reflection shift convention; for a negative sign the angular shift is intercept+1. Composition is (s+e*s',t+f*t',e*e',f*f'), with modular intercepts. Inverse is (-e*s,-f*t,e,f). The group acts transitively on all 1728 cells; stabilizer size is four. A translation/reflection preserves periodic Manhattan and squared flat angular-grid distances; it need not preserve embedded torus distances. For n even, reflections i -> -i+s fix two cells if s is even and none if odd. The chamber enumerates every group element and fixed-cell count, and visualizes a selected orbit and its inverse. Native tests exhaust all ordered pair products for closure; associativity follows algebraically from the affine law and is sampled using generators, not exhaustively tested over all triples. No claim that this is the full automorphism group of every possible geometry or that every element commutes with the foam dynamics. Simulation only.

## Seed poem · 3 / 6 / 9

Invariants preserve ancestry.

Every transformation retains its complementary inverse.

Geometry changes coordinates without abandoning its enduring relational constitution.

.dlw
