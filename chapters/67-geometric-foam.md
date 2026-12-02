# GA-067 — The Architecture of Geometric Foam

A toy geometric foam on the Poincare disk. Start from a regular Euclidean hexagonal triangular mesh, recursively subdivide each triangle into four using shared edge midpoints, and apply a seeded radial twist to every vertex. The twist is F(r,theta)=(r,theta+A sin(2 pi r) sin(phase+seedPhase)). It preserves radii and is invertible by subtracting the same angular displacement. In smooth polar coordinates its area Jacobian is one; because the Poincare area density depends only on radius it also preserves smooth hyperbolic area. It is not generally a hyperbolic isometry. Straight chords between transformed vertices approximate the smooth curved edges; their individual areas need not be preserved.

The mesh begins with 7 vertices, 12 edges, 6 triangular faces. At depth d, F=6*4^d, B=6*2^d, E=(3F+B)/2, V=1+E-F. The abstract disk Euler characteristic remains 1. Shared vertex indexing preserves combinatorial adjacency, even if a coarse straight-chord rendering folds. Signed face areas are checked and flips reported rather than suppressed. The simulated fluctuations are deterministic and bounded, not physical Planck-scale fluctuations. No quantum gravity or physical measurements are claimed.

## Seed poem · 3 / 6 / 9

Foam preserves ancestry.

Fluctuating cells retain their shared boundaries.

Geometry remembers continuity while simulated fluctuations reshape its surface.

.dlw
