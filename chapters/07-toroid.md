# Chapter Seven — The Architecture of the Toroid

A ring torus is a circle of radius r swept around a coplanar axis at distance R from its center, with R>r>0. Its surface is parameterized by P(u,v)=((R+r cos v)cos u,(R+r cos v)sin u,r sin v). Both angles are periodic modulo 2π. The surface is two-dimensional even though its embedding uses three coordinates.

Writing ρ=√(x²+y²), the parameterization satisfies (ρ−R)²+z²=r². Because R>r, ρ is positive everywhere. The partial derivatives in u and v are orthogonal, with lengths R+r cos v and r. Their cross product therefore has magnitude r(R+r cos v). Integration over both angles gives surface area 4π²Rr. The volume enclosed by the surface is 2π²Rr², obtained by integrating cylindrical volume over the meridional disk: its first moment about the axis equals R times the disk area πr². These statements concern a mathematical ring torus, not a physical spacetime model.

A periodic mesh with m major and n minor samples has mn vertices, 2mn quadrilateral edges and mn faces when both indices wrap modulo their sample counts (m,n≥3). Thus V−E+F=0. In the laboratory the wireframe is a sampled representation, not the exact continuous surface. The 48×36 mesh has 1728 vertices, 3456 edges and 1728 quadrilateral faces. The observer can change the major and minor radii, rotate the projection, and generate deterministic successor configurations. This is not a proof that arbitrary toroidal physical systems possess the same dynamics.

AKASHA records both radii as integer tenths, with a separate GA007 hash domain. The viewing rotation is presentation-only and not included in these receipts. Native qualification compares both periodic seams and the implicit surface equation over nine radius pairs and 48×36 angular samples. Floating-point tolerances are explicit. A separate quadrature checks the area formula. The kernel limits major radius to one million numerical units; the browser uses a narrower range. The session chain does not provide independent custody or durable storage.

## Seed poem · 3 / 6 / 9
*Recurrence becomes surface.*

*Two periodic directions preserve continuous relationships.*

*Geometry returns through complementary cycles without erasing its ancestry.*

.dlw
