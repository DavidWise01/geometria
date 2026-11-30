# Chapter Six — The Architecture of the Tesseract

A tesseract is the Cartesian product of four unit intervals. Its sixteen vertices are indexed by four binary digits. In our centered visualization the coordinate values are −1 and +1, so the displayed edge length is two rather than one. Its four-dimensional hypervolume is therefore 16, whereas the unit tesseract has hypervolume one.

A k-dimensional face fixes 4−k coordinates to endpoints and allows k coordinates to vary. Choosing the free coordinates and assigning the remaining endpoints gives N(k)=2^(4−k) C(4,k). The resulting face counts are 16,32,24,8,1. Each edge changes exactly one bit; every vertex has degree four.

Rotation in four-dimensional Euclidean space is described using coordinate planes rather than a unique axis. There are six coordinate planes: xy, xz, xw, yz, yw, zw. A plane rotation changes two coordinates by (a cos θ−b sin θ, a sin θ+b cos θ). The other coordinates remain unchanged. Expanding the squares proves preservation of squared norm; applying the negative angle gives the inverse. A composition of plane rotations preserves the same norm and has determinant +1.

Our generative chamber first rotates in one selected 4D plane, then projects into three dimensions by (x,y,z) times 4/(4−w). The centered tesseract vertices have norm two, so the projection denominator is at least two, even after rotation. A second fixed orthographic viewing transformation projects three dimensions onto the canvas. Apparent lengths and angles in the picture need not equal their four-dimensional originals. The fourth spatial coordinate is distinct from the temporal index of an observation.

The native regression enumerates sixteen vertices, six planes and 360 integer angles in degrees: 34,560 configurations. Each checks norm preservation, inverse recovery and finite perspective projection. These floating-point checks use a tolerance of 10^-12 for norm and inverse; they are not a substitute for the exact algebraic identity. The browser records plane and integer angle, not merely the resulting image, in a distinct GA006 SHA-256 session chain. Native replay of this chain, persistence and external custody remain outstanding.

## Seed poem · 3 / 6 / 9
*Dimension preserves relationship.*

*Four directions unfold through complementary planes.*

*Every projection reveals geometry without exhausting its ancestral structure.*

.dlw
