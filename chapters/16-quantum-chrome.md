# GA-016 — The Architecture of Quantum Chrome

A qubit density operator is Hermitian, positive semidefinite and unit trace. In Bloch coordinates rho=(I+xX+yY+zZ)/2, the admissible ball has radius at most one. Eigenvalues are (1±r)/2, purity (1+r²)/2, and entropy −sum lambda log2(lambda), with 0 log 0 defined as zero.

Dephasing retention k in [0,1] maps (x,y,z) to (kx,ky,z). Depolarization retention m in [0,1] multiplies all coordinates by m. Both are completely positive trace-preserving channels on the qubit. These parameterized channels are simulations, not a measured physical noise process. Dephasing leaves diagonal populations unchanged; depolarization need not.

The reduced pure-state purity from GA-015 is recovered with radius sqrt(1−C²). AKASHA preserves the source state and channel parameters separately. Hilbert −1, Hotel 0 and Jacobi +1 are symbolic witnesses, not mathematical identifications with physical operators.

Coherence preserves relationship.
Complementary observations retain their normalized ancestry.
Entropy measures uncertainty without rewriting the state that preceded it.

.dlw