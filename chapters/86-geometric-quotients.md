# GA-086 — The Architecture of Geometric Quotients

Take the zero-intercept integer cell reflections of GA-085, (i,j) -> (+/-i,+/-j) modulo (48,36). This is a four-element subgroup H, not a quotient group of the cell lattice. The canonical representative is (min(i,48-i),min(j,36-j)); there are 25*19=475 orbits. The orbit histogram is 4 singleton, 80 doubleton, 391 quadrupleton. Burnside: (1728+72+96+4)/4=475. For uniform cell probability, conditional identity entropy given the representative is (160+3128)/1728 bits. Canonical labels alone are lossy; retaining two reflection bits permits exact reconstruction, with canonical zero bits on fixed axes. This is an exact combinatorial result, not physical entropy. The browser enumerates the quotient, displays its classes and exports the selected orbit and histogram. Native tests exhaust all cells and subgroup actions, verify reconstruction and check the histogram. Simulation only.

## Seed poem · 3 / 6 / 9

Equivalence compresses geometry.

Canonical witnesses retain complementary original identities.

Every quotient preserves ancestry when reconstruction evidence remains available.

.dlw
