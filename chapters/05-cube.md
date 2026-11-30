# Chapter Five — The Architecture of the Cube

Distance requires one direction, area requires two independent directions, and volume requires three. Let u, v and w be vectors in three-dimensional real space. Their scalar triple product u·(v×w) is the signed volume of the parallelepiped spanned by the ordered vectors. Expansion of the cross product yields a(ei−fh)−b(di−fg)+c(dh−eg), where u=(a,b,c), v=(d,e,f), w=(g,h,i).

The six-term determinant expansion supplies a separate computational expression. Interchanging two rows reverses the sign; cyclic permutation preserves it; repeated rows give zero. These identities follow from the alternating multilinearity of the determinant. A zero determinant means the three vectors are linearly dependent, so their three-dimensional volume vanishes even when some faces have nonzero area.

A cube is a special parallelepiped with equal nonzero edge lengths and mutually orthogonal adjacent edges. For edge length s its unsigned volume is s³. Its eight vertices can be indexed by three bits: p(k)=b₀u+b₁v+b₂w. Edges join indices that differ by exactly one bit. There are 12 such edges and three incident edges per vertex. These are combinatorial edges, even when a degenerate projection makes some vertices coincide.

The browser laboratory projects the generated vertices through rotations about two axes followed by orthographic projection. These rotations modify the display, not the underlying determinant. The engine accepts signed 32-bit coordinates and promotes products to i128; six triple products of these bounded coordinates fit safely. The regression enumerates 27³=19,683 ordered triples of ternary vectors and compares the two determinant expressions, swapped orientation, cyclic invariance and repeated-vector collapse.

AKASHA records all nine coordinates and the signed volume, using a separate GA005 digest domain. The browser chain is session-local. Its verification does not establish independent custody, durable history or native replay parity. A projected image alone cannot recover arbitrary three-dimensional coordinates; the mathematical record therefore retains the unprojected basis.

## Seed poem · 3 / 6 / 9
*Volume preserves direction.*

*Three independent witnesses reveal spatial existence.*

*Geometry remembers every direction while dimensions unfold through time.*

.dlw
