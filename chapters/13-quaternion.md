# GA-013 — The Quaternion Architecture

Hamilton's algebra has basis 1,i,j,k with i²=j²=k²=ijk=−1. Multiplication is associative but not commutative. Conjugation reverses products: conjugate(pq)=conjugate(q)conjugate(p). Norms multiply.

A unit quaternion q=(cos(θ/2), sin(θ/2)n) rotates a pure imaginary vector v by q v conjugate(q), where n is a unit axis. Both q and −q produce the same spatial rotation. The unit quaternions form S³ and double-cover SO(3); the quaternion returns to its original representative after 4π, although the spatial rotation repeats after 2π.

For the Hopf map of GA-012, identifying (a,b,c,d) with q=a+bi+cj+dk gives q i conjugate(q) with imaginary coordinates (a²+b²−c²−d²,2(bc+ad),2(bd−ac)). The GA-012 complex convention instead corresponds to conjugate(q) i q, whose imaginary coordinates are (h_z,h_y,h_x). Thus the Hopf map agrees up to a permutation of coordinates. Common complex phase acts by left multiplication by exp(it), leaving conjugate(q) i q invariant.

AKASHA preserves both representatives and the ordered product. Equivalent rotations do not imply identical historical records.

Rotation preserves ancestry.
Complementary representatives share one spatial rotation.
Ordered multiplication remembers every transformation without surrendering its invariant.

.dlw