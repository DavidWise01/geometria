# Chapter Four — The Architecture of the Square

Two vectors u=(a,b), v=(c,d) define the parallelogram with ordered vertices 0,u,u+v,v. Their determinant Δ=ad-bc is oriented area relative to the usual positively oriented coordinate basis. The physical area is |Δ|. When Δ=0 the vectors are linearly dependent, including the possibility that both vanish.

The shoelace formula gives twice the oriented area as the sum of successive coordinate cross products. The origin contributes zero at either end. The two interior products are u×(u+v)=u×v and (u+v)×v=u×v, so the sum is 2Δ. This proves the formula independently of the finite regression enumeration.

Exchange the two vectors and the sign reverses. Repetition collapses the area to zero. A unit square with u=(1,0),v=(0,1) has oriented area +1; exchanging the basis gives -1. A square is only a special parallelogram: its adjacent vectors are perpendicular and equal in length.

The native Rust implementation promotes coordinates to i128 before multiplication and checks subtraction. The regression grid enumerates all 9^4=6561 ordered quadruples with entries -4 through +4, comparing determinant with shoelace area, reversed orientation and repeated-vector collapse.

The generative browser chamber draws the actual ordered parallelogram and its basis vectors. Palette and orientation of the display are separate from the mathematical coordinates. A deterministic successor updates the coordinates; a separate receipt records the four operands, signed result and previous SHA-256 digest. GA-004 uses its own ledger domain and does not silently reinterpret earlier Fibonacci receipts. Browser receipts remain session-local; independent custody and Rust replay of GA-004 receipts are future work.

## Seed poem · 3 / 6 / 9
*Direction creates area.*

*Opposing orientations preserve their geometric relationship.*

*Independent directions unfold dimensions without forgetting their common origin.*

.dlw
