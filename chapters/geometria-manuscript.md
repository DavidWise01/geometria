# Geometria

Dec 17, 2026 · @fiddler

Geometria climbs from a single balanced point to the exceptional symmetry of seven dimensions, and keeps a record of every step it takes.

## The Shape of the Book

The book has 13 chapters of 13 sections each, 169 sections in all, with one Interlude at the center. Because 169 is odd, no point sits exactly between two equal halves. The Interlude therefore stands inside Chapter 7, the middle chapter, between §7.6 and §7.7: 84 sections come before it and 85 after.

The chapters climb in dimension and then turn inward. Chapters 1 to 6 build from zero to the four-dimensional cube. Chapter 7 bends a line into a ring. The Interlude draws the seven lines on which the second half is built. Chapters 8 to 13 follow the ring into linked circles, rotations, light, foam, custody, and finally the seven-dimensional exceptional geometry.

| Part | Chapters | Movement |
| --- | --- | --- |
| Ascent | 1 to 6 | point, record, proportion, area, volume, four dimensions |
| Center | 7 and the Interlude | the ring, and the seven lines |
| Return | 8 to 13 | linking, rotation, spectra, foam, custody, the exceptional |

## How Each Chapter Is Built

Every chapter keeps the same frame of thirteen. Sections 1 to 10 carry the geometry, stated and derived. Section 11 is the record: what the laboratory and its ledger keep, and what they cannot prove. Section 12 is the toddler corner, the same chapter told to a five-year-old. Section 13 is the seed poem in three lines, 3, 6, 9.

After each chapter’s seed poem stands a lettered Note, A to M, written in the manner of Ada Lovelace’s notes on the Analytical Engine. Each Note gives the chapter’s central computation as a table of operations in the form of her Note G: numbered operations, the variable columns V₁, V₂, … they act on, the column that receives each result, and a statement of what it holds. The Notes stand outside the 13 sections, as her notes stood outside the paper they annotated, so the book’s count stays 13 × 13. Note G falls on Chapter 7, at the center.

For the youngest reader: a long time ago, a woman named Ada wrote instructions for a machine made of gears, step by step, so it could do a long sum all by itself. Nobody had written instructions like that before. After every chapter of this book there is a little page of her kind of instructions: do this, then this, then this, and here’s the answer. Every one of those pages was tried on a pretend version of her machine to make sure it really works.

## The Stamps

Every claim of fact in a record section carries one of three marks.

- **LIT**: checked for this manuscript, by running the repository’s own verifier and comparing its output with the committed receipt.
- **AMBER**: stated in the repository or derived in the text, but not rerun for this manuscript.
- **DEAD**: shown false. A dead claim stays in the book with the reason it died.

A proof written out in the text is checked by reading it. A machine regression is a separate check, and a ledger is a third. None of them substitutes for the others, and none is an independent human witness.

## For the Youngest Reader

This is a book about shapes, and about remembering. It starts with one dot sitting very still. Then the dot learns to make a line, the line makes a square, the square makes a box, and the box makes a stranger box you can only imagine. In the middle of the book, a line bends around until it touches its own tail and makes a ring, like a doughnut. After that the rings start holding hands, spinning, glowing, bubbling and keeping secrets. At the very end there is a shape with seven sides to its world, and a rule that says exactly how close any little triangle is to being a perfect one. And all the way through, the book writes down everything that happened, so nobody can pretend it happened differently.

## Chapter 1 · The Fulcrum

Zero, a point and an origin are three different ideas, and the book begins by keeping them apart.

### 1.1 Before the First Dimension

Before there is length there is position, and before position there is the act of choosing one. Geometry starts not with a shape but with a place to stand. This chapter has no lengths in it yet. It has only balance, and the record of what was balanced.

### 1.2 Zero Is an Answer

Zero is the additive identity: for every integer a, a + 0 = a. It is defined by what it does to other numbers, not by what it is. Zero is the result of an operation, and many different operations reach it. That is the first thing to remember, and the first thing a careless record forgets.

### 1.3 The Point

A point is a position with no extent. It has no length, no width and no direction. Two points can be compared only by what lies between them. On its own a point carries no information except that it is somewhere.

### 1.4 The Origin Is a Choice

An origin is a point chosen as the reference for all others. On the number line it is placed at 0, but the placement is a convention. Move the origin and every coordinate changes, while every distance stays the same. Coordinates describe a choice; distances describe the geometry.

### 1.5 The Fulcrum

Take a and its opposite, −a. Their sum is zero:

```latex
(-a) + a = 0
```

The two positions balance on the origin like weights on a lever. The origin becomes their fulcrum, the point about which they are symmetric.

### 1.6 What the Sum Forgets

The separation between a and −a is 2|a|. The pair (1, −1) and the pair (1000, −1000) both sum to zero, yet one spans 2 and the other spans 2000. The sum alone cannot tell them apart. A zero result is not an empty history; it is a history with its details discarded.

### 1.7 Keeping the Operands

The remedy is simple: record the operands, not just the result. A record that stores (a, −a, 0) can recover the separation, the sign of each side and the order in which they were combined. A record that stores only 0 cannot. Every later chapter applies this rule to a larger object.

### 1.8 Reflection

The map x → −x reflects the line through the origin. It sends each point to its opposite and leaves exactly one point fixed: zero. The fulcrum is the fixed point of the reflection. Symmetry is a transformation that changes positions while preserving a relationship, here the balance about zero.

### 1.9 Machine Integers

A computer’s integers are finite. In a signed 64-bit integer, the smallest value has no positive counterpart: negating it overflows. The laboratory’s native kernel promotes signed inputs to 128 bits before negating, so even the extreme value balances correctly. This finite model is a careful approximation of the integers, not the integers themselves.

### 1.10 From Balance to Line

Given any two points b and c, their fulcrum is the midpoint (b + c)/2. Moving the origin to that midpoint turns them into a and −a. Every pair of points, then, defines a line and a balance point on it. The first dimension is born from a pair and the place where they balance.

### 1.11 The Record

The additive fulcrum is laboratory study GA-001. Its native kernel promotes to 128-bit arithmetic before negation, including the most negative 64-bit value (AMBER: stated in the repository, not rerun for this manuscript). The algebra of §1.5 and §1.6 is proved in the text. A browser record is session-local: it shows what was computed in one sitting, not that it was kept.

### 1.12 Toddler Corner

Put one teddy on each end of a seesaw, the same size, the same distance from the middle. The seesaw sits flat. The middle is the balance point. Now try a big teddy far away and a big teddy far away on the other side: still flat. If someone only tells you “it was flat,” you can’t know which teddies were there. So we write down the teddies, not just “flat.”

### 1.13 Seed Poem · 3 / 6 / 9

*Zero preserves symmetry.*

*Opposing positions reveal their shared fulcrum.*

*Existence emerges through relationships without erasing their original distinctions.*

### Note A · Upon the Fulcrum

The Engine is a faithful clerk. When it takes a from nothing and adds the two results together it arrives at nothing; yet the columns that held a and −a are not obliged to forget them, unless the cards direct that they be cleared. The operation may vanish into zero while the columns keep its operands, and that is the whole doctrine of the chapter.

| Op | Nature | Acted upon | Receives | Statement of result |
| --- | --- | --- | --- | --- |
| 1 | − | 0, V₁ | V₂ | V₂ = −a |
| 2 | + | V₁, V₂ | V₃ | V₃ = 0, the balance |
| 3 | − | V₁, V₂ | V₄ | V₄ = 2a, the separation |

When the table ends, V₁ and V₂ still hold a and −a. Run on an engine simulator for a = 1, 7, −13 and 1000 (LIT).

## Chapter 2 · The Shadow

Two equal values can have different histories, and the Fibonacci sequence shows it in its second step.

### 2.1 The Shadow of One

The sequence opens with 0, 1, 1. The two ones are equal in value and different in origin. The first is given; the second is earned, as 0 + 1. A record that merges them by value loses the fact that one of them was computed. This is the shadow of one: a copy that looks identical and came from somewhere else.

### 2.2 The Recurrence

The Fibonacci numbers are defined by two starting values and one rule:

```latex
F(0) = 0, \quad F(1) = 1, \quad F(n+2) = F(n+1) + F(n)
```

Every later value is the sum of the two before it. Each term has two parents, and the rule remembers both.

### 2.3 Uniqueness

These conditions determine one and only one sequence. The proof is by induction. The first two values are fixed. If two sequences agree on their first k values, both compute the next as the same sum, so they agree on k + 1 values. No other sequence can satisfy the same start and the same rule.

### 2.4 Index Is Identity

Since equal values can occur at different positions, the honest name of a term is its index, not its value. F(1) and F(2) are both 1 and are not the same term. Each receipt in the laboratory records the observation number, the Fibonacci index, the value and the digest of the previous receipt. Repeated observations of the same term are kept as separate receipts.

### 2.5 Squares Into Rectangles

Place a unit square. Attach a second unit square to its right edge. Attach a square of side 2 to the top of the resulting rectangle, then sides 3, 5, 8, turning left, bottom, right and top in rotation. After k squares the rectangle measures F(k) by F(k + 1), up to orientation. Each new square makes the next rectangle by the recurrence itself.

### 2.6 The Area Identity

The rectangle’s area equals the total area of the squares inside it:

```latex
F(1)^2 + F(2)^2 + \cdots + F(k)^2 = F(k)\,F(k+1)
```

The picture is the proof: the squares tile the rectangle exactly, with no gaps and no overlaps. Induction confirms it, since adding F(k+1)² to F(k)F(k+1) gives F(k+1)F(k+2).

### 2.7 Arcs Are Not a Spiral

The familiar spiral drawn through these squares is made of quarter circles, one per square. It is an approximation. A true logarithmic spiral grows by the same factor in every equal turn; the quarter-circle chain grows in steps and changes curvature at every seam. The drawing is decorative. The integers are the mathematics.

### 2.8 Growth

Each term is roughly 1.618 times the one before, and the ratio settles toward a fixed number as n grows. That number, and why the ratio approaches it, is the subject of Chapter 3. Here it is enough to see that a two-parent rule produces steady proportional growth.

### 2.9 The Machine Boundary

The native kernel stores values in unsigned 64-bit integers. F(93) = 12,200,160,415,121,876,738 fits; F(94) = 19,740,274,219,868,223,167 exceeds the 64-bit maximum of about 1.8 × 10¹⁹. The kernel therefore accepts indices 0 through 93 and refuses larger ones. The browser uses arbitrary-precision integers and has no such ceiling.

### 2.10 The Chain of Receipts

Each receipt is encoded as fixed bytes: a domain label, three unsigned 64-bit fields (receipt index, Fibonacci index, value) and the 32-byte digest of the previous receipt. Its own SHA-256 digest is the next receipt’s link. The first receipt links to 32 zero bytes. Change any field of any receipt and every later digest changes.

### 2.11 The Record

Fibonacci indexed ancestry is study GA-002. The kernel bound at index 93 and the byte layout shared between Rust and the browser are stated in the repository (AMBER: not rerun for this manuscript). The values of F(93) and F(94) in §2.9 are exact. A hash chain reveals an inconsistent alteration; it cannot stop someone from rebuilding the whole chain from scratch, and it is not an independent witness.

### 2.12 Toddler Corner

You have two red blocks that look exactly the same. But one came out of the box, and you built the other one by sticking two halves together. They look the same, but they have different stories. So we give each block a number, block one and block two, and we write down where each one came from.

### 2.13 Seed Poem · 3 / 6 / 9

*Equality preserves difference.*

*Each recurrence inherits two distinct witnesses.*

*One enduring record preserves emergence without collapsing ancestral identities.*

### Note B · Upon the Shadow

Here the Engine first shows what separates it from a calculating machine. The same three cards, returned to again and again, carry the sequence forward with no new instruction; the cycle is the recurrence made mechanical. Observe, however, that each pass overwrites V₁. The Engine, unlike the record of this chapter, forgets every ancestor but the last two.

| Op | Nature | Acted upon | Receives | Statement of result |
| --- | --- | --- | --- | --- |
| 1 | + | V₁, V₂ | V₃ | V₃ = F(k+1) |
| 2 | + | V₂, 0 | V₁ | V₁ = F(k), a transfer |
| 3 | + | V₃, 0 | V₂ | V₂ = F(k+1), a transfer |

Begin with V₁ = 0 and V₂ = 1. Operations 1 to 3 form a cycle; repeated n − 1 times, they leave F(n) on V₂. Run for every n from 2 to 49 (LIT).

## Chapter 3 · The Golden Ratio

The ratio of consecutive Fibonacci numbers approaches φ = (1 + √5)/2 and never reaches it.

### 3.1 The Ratio That Settles

Divide each Fibonacci number by the one before: 1, 2, 1.5, 1.667, 1.6, 1.625, 1.615, 1.619. The values swing above and below a single number and close in on it. This chapter names that number, proves the ratios approach it, and shows why no ratio ever lands on it.

### 3.2 The Step and Its Inverse

Write one step of the recurrence as a map on pairs: T(a, b) = (b, a + b). It has an exact inverse over the integers: T⁻¹(c, d) = (d − c, c). Every pair has exactly one predecessor. Run backward from (1, 1) and the sequence continues into the negative indices: 0, 1, −1, 2, −3, 5, with alternating signs.

### 3.3 The Matrix

The same step is multiplication by a matrix:

```latex
M = \begin{pmatrix} 1 & 1 \\ 1 & 0 \end{pmatrix}, \qquad \det M = -1
```

A determinant of −1 means the step preserves area and reverses orientation. Each step flips the plane over while growing it along one direction and shrinking it along another.

### 3.4 Powers of the Matrix

For n ≥ 1, induction gives

```latex
M^n = \begin{pmatrix} F(n+1) & F(n) \\ F(n) & F(n-1) \end{pmatrix}
```

The case n = 1 is M itself. Multiplying the formula for n by M produces the formula for n + 1, by the recurrence in each entry.

### 3.5 Cassini’s Identity

Take determinants of both sides of §3.4. The left side is (−1)ⁿ, because determinants multiply. The right side is F(n+1)F(n−1) − F(n)². So

```latex
F(n+1)\,F(n-1) - F(n)^2 = (-1)^n
```

The square of each term misses the product of its neighbours by exactly one, with alternating sign.

### 3.6 The Two Roots

The matrix M has characteristic equation x² = x + 1. Its roots are

```latex
\varphi = \frac{1+\sqrt5}{2} \approx 1.618, \qquad \psi = \frac{1-\sqrt5}{2} \approx -0.618
```

Their sum is 1, their product is −1, and ψ = −1/φ. The golden ratio is the growth factor; ψ is its shadow, smaller than one in size and negative in sign.

### 3.7 Binet’s Formula

Every Fibonacci number is a difference of powers of the two roots:

```latex
F(n) = \frac{\varphi^n - \psi^n}{\sqrt5}
```

Both sides agree at n = 0 and n = 1, and both obey the recurrence, because φ and ψ each satisfy x² = x + 1. By the uniqueness of §2.3 they agree everywhere.

### 3.8 Why the Ratio Converges

Divide F(n+1) by F(n) using Binet. Since |ψ/φ| ≈ 0.382 < 1, the powers of ψ fade relative to those of φ, and the ratio tends to φ. The sign of ψⁿ alternates, so the error alternates too: the ratios fall above and below φ in turn, as §3.1 showed.

### 3.9 Never Equal

Every ratio F(n+1)/F(n) is a fraction of integers; φ is irrational, because √5 is. No finite ratio equals φ. The continued fraction of φ is 1 + 1/(1 + 1/(1 + …)), all ones, and its truncations are exactly the Fibonacci ratios. All ones is the slowest possible convergence, which is why φ is called the hardest number to approximate by fractions.

### 3.10 Reversible Is Not Historical

Section 3.2 shows that any state can be run backward to a unique predecessor. That makes the process reversible. It does not prove that any particular past state ever occurred. Reconstruction says what must have come before if this state came from the rule. A record says what did happen. The two answers can differ.

### 3.11 The Record

The golden ratio is study GA-003. The repository’s native kernel checks Cassini’s identity at all 92 admissible indices, all 92 forward and inverse transitions, and the rejected boundaries (AMBER: not rerun for this manuscript). The identities in §3.3 to §3.9 are proved in the text. Bounded tests complement the algebra; they do not replace it.

### 3.12 Toddler Corner

Imagine a stair where each step is a little bigger than the last, always about one and a half times bigger and a bit more. If you measure how much bigger each step is, the answer keeps wobbling, a little too big, then a little too small, getting closer to one special number every time. You can get very, very close to that number, but you can never land exactly on it. It’s like a hug that is always almost there.

### 3.13 Seed Poem · 3 / 6 / 9

*Proportion preserves ancestry.*

*Every recurrence carries its complementary shadow.*

*Geometry unfolds through time while retaining its ancestral relationships.*

### Note C · Upon the Golden Ratio

Three operations suffice to ask the sequence whether it keeps its promise. The answer is always one, positive and negative by turns. The Engine cannot prove that it will always be so; the proof of §3.5 does that. What the Engine can do is ask as often as patience allows, and never tire of asking.

| Op | Nature | Acted upon | Receives | Statement of result |
| --- | --- | --- | --- | --- |
| 1 | × | V₃, V₁ | V₄ | V₄ = F(n+1)F(n−1) |
| 2 | × | V₂, V₂ | V₅ | V₅ = F(n)² |
| 3 | − | V₄, V₅ | V₆ | V₆ = (−1)ⁿ |

The input columns hold V₁ = F(n−1), V₂ = F(n), V₃ = F(n+1). Run for every n from 1 to 39 (LIT).

## Chapter 4 · The Square

Two directions make an area, and the order in which they are taken gives that area a sign.

### 4.1 Direction Creates Area

A single direction makes a line and measures length. Area needs a second direction that does not lie along the first. The square is the simplest picture of this, but the real object is any pair of independent directions and the region they sweep together.

### 4.2 Two Vectors, One Parallelogram

Let u = (a, b) and v = (c, d). Starting at the origin, the ordered vertices 0, u, u + v, v trace a parallelogram. Its shape is set entirely by the two vectors. A square, a rectangle and a rhombus are special cases; the general case is a slanted four-sided region.

### 4.3 The Determinant

The oriented area of that parallelogram is

```latex
\Delta = \det\begin{pmatrix} a & c \\ b & d \end{pmatrix} = ad - bc
```

The physical area is |Δ|. The sign of Δ carries one more piece of information: which way round the parallelogram is traced.

### 4.4 Orientation

If turning from u toward v is counterclockwise, Δ is positive. If it is clockwise, Δ is negative. The unit square with u = (1, 0) and v = (0, 1) has Δ = +1. The same square taken in the other order has Δ = −1. Same region, opposite orientation.

### 4.5 Swap and Collapse

Exchanging the two vectors reverses the sign: det(v, u) = −det(u, v). Repeating a vector collapses the area: det(u, u) = 0. More generally Δ = 0 exactly when u and v are linearly dependent, including the case where either is zero. No second direction, no area.

### 4.6 Shear Leaves Area Alone

Add any multiple of u to v. The parallelogram slants but keeps its base and its height, so its area does not change: det(u, v + tu) = det(u, v) + t·det(u, u) = det(u, v). This is the algebraic form of an old observation: stacks of thin slices shifted sideways keep their total area.

### 4.7 The Shoelace Proof

The shoelace formula gives twice the oriented area of a polygon as the sum of cross products of successive vertices. For 0, u, u + v, v the terms that touch the origin vanish. The two remaining terms are u × (u + v) = u × v and (u + v) × v = u × v. Their sum is 2Δ. The formula and the determinant agree, by algebra rather than by enumeration.

### 4.8 The Square as a Special Case

In terms of lengths and the angle θ from u to v, Δ = |u||v| sin θ. A square is the case |u| = |v| and θ = 90°, where the area is |u|². The square is the parallelogram whose two directions are as independent as possible and equally long.

### 4.9 Area Under a Linear Map

Apply a linear map A to the whole plane. Every region’s area is multiplied by |det A|, and orientation flips when det A < 0. Since det(AB) = det A · det B, scalings compose by multiplication. Chapter 3’s matrix M has determinant −1: it preserves area and flips orientation at every step.

### 4.10 The Finite Check

The native kernel promotes coordinates to 128-bit integers before multiplying and checks the subtraction. Its regression grid takes every ordered quadruple of entries from −4 to +4, 9⁴ = 6,561 cases. For each it compares determinant with shoelace area, swapped orientation and repeated-vector collapse.

### 4.11 The Record

Oriented area is study GA-004. The 6,561-case grid and the 128-bit promotion are stated in the repository (AMBER: not rerun for this manuscript). Each browser receipt stores the four coordinates, the signed result and the previous digest, under its own GA-004 domain so it cannot be confused with Fibonacci receipts. The display’s colours and rotation are kept apart from the coordinates. Browser receipts are session-local; native replay and independent custody remain future work.

### 4.12 Toddler Corner

Take two crayons and lay them on the table so they start at the same spot. Push them apart like a pair of open scissors. The space between them, filled in as a slanted box, is the area. If the crayons lie on top of each other, there’s no space at all. And if you swap which crayon is first, the box is the same size, but you went round it the other way.

### 4.13 Seed Poem · 3 / 6 / 9

*Direction creates area.*

*Opposing orientations preserve their geometric relationship.*

*Independent directions unfold dimensions without forgetting their common origin.*

### Note D · Upon the Square

The Engine is indifferent to whether its result is positive or negative. The sign of V₇ arrives with the same composure as its size, and it is the sign that tells which way round the figure was traced. Exchange the cards for a and c with those for b and d, and the Engine returns the same magnitude with the opposite sign, as faithfully as §4.5 requires.

| Op | Nature | Acted upon | Receives | Statement of result |
| --- | --- | --- | --- | --- |
| 1 | × | V₁, V₄ | V₅ | V₅ = ad |
| 2 | × | V₂, V₃ | V₆ | V₆ = bc |
| 3 | − | V₅, V₆ | V₇ | V₇ = Δ, the oriented area |

Run on all 625 quadruples with entries from −2 to +2 (LIT). Known-bad: with operation 3 changed to addition, the table fails (LIT).

## Chapter 5 · The Cube

Three independent directions make a volume, and the determinant gives that volume a sign.

### 5.1 Three Directions

Length needs one direction, area two, volume three. Each new direction must leave the space spanned by the ones before. Three vectors that lie in a common plane, however long, enclose no volume at all.

### 5.2 The Triple Product

For vectors u, v, w in three-dimensional space, the scalar triple product u · (v × w) is the signed volume of the parallelepiped they span, a slanted box with parallel opposite faces. It is the determinant of the 3 × 3 matrix with u, v and w as its rows.

### 5.3 The Expansion

With u = (a, b, c), v = (d, e, f), w = (g, h, i):

```latex
u \cdot (v \times w) = a(ei - fh) - b(di - fg) + c(dh - eg)
```

Each term pairs one coordinate of u with a 2 × 2 area from v and w. Volume is built from area the way area was built from length.

### 5.4 Swap, Cycle, Repeat

Exchanging any two vectors reverses the sign. Rotating all three in a cycle, (u, v, w) → (v, w, u), preserves it. Repeating any vector gives zero. These three facts follow from one property: the determinant is linear in each row and changes sign when two rows trade places.

### 5.5 Flat Boxes

When the triple product is zero, the three vectors are linearly dependent and lie in a plane. Their faces can still have area. Two of them may span a large parallelogram, but the third adds no height, so the box has none. Zero volume with nonzero faces is the three-dimensional form of the collapse in §4.5.

### 5.6 The Cross Product

The cross product v × w is perpendicular to both v and w, with length equal to the area of the parallelogram they span. Its direction follows the right-hand rule. In this dimension the cross product is a gift; in most dimensions no such product of two vectors exists. It returns in Chapter 13, where its only other home, seven dimensions, holds the exceptional geometry.

### 5.7 The Cube

A cube is the parallelepiped whose three edges are equal in length and mutually perpendicular. For edge length s its volume is s³. Like the square in §4.8, it is the box whose directions are as independent as possible and equally long.

### 5.8 Bits for Vertices

The eight vertices can be named by three binary digits: p(k) = b₀u + b₁v + b₂w, with each b equal to 0 or 1. Two vertices share an edge when their names differ in exactly one digit. That gives 12 edges, 3 at each vertex, and 6 square faces. Vertices minus edges plus faces is 8 − 12 + 6 = 2, as for every surface shaped like a sphere.

### 5.9 What a Projection Loses

The laboratory rotates the cube about two axes and projects it flat onto the screen. Rotation changes the picture, not the determinant. Projection does more: it maps three coordinates to two, and a single picture cannot recover the depths it discarded. The record therefore keeps the unprojected vectors, not the image.

### 5.10 The Finite Check

The engine accepts signed 32-bit coordinates and promotes products to 128 bits. The regression enumerates every ordered triple of ternary vectors, 27 vectors in all: 27³ = 19,683 triples. For each it compares the two determinant formulas, swapped orientation, cyclic invariance and repeated-vector collapse.

### 5.11 The Record

Oriented volume is study GA-005. The 19,683-triple regression and the 128-bit promotion are stated in the repository (AMBER: not rerun for this manuscript). Each receipt records all nine coordinates and the signed volume in a separate GA-005 digest domain. The browser chain is session-local: it does not establish independent custody, durable history or replay by the native kernel.

### 5.12 Toddler Corner

Three sticks poking out from one corner, each pointing a different way, make the corner of a box. Fill in the box and that’s its volume, how much sand it could hold. If all three sticks lie flat on the table, the box is squashed flat and holds no sand at all, even though it still has a big flat face. A real box needs sticks pointing three different ways.

### 5.13 Seed Poem · 3 / 6 / 9

*Volume preserves direction.*

*Three independent witnesses reveal spatial existence.*

*Geometry remembers every direction while dimensions unfold through time.*

### Note E · Upon the Cube

Volume is area taken three times over, and the table shows it plainly. Three small determinants are formed, each is weighed by one coordinate of the first vector, and the three are gathered with alternating signs. Fourteen operations: nine multiplications, four subtractions and one addition. The order of the cards is the expansion of §5.3, written as a procedure instead of a formula.

| Op | Nature | Acted upon | Receives | Statement of result |
| --- | --- | --- | --- | --- |
| 1 | × | V₅, V₉ | V₁₀ | ei |
| 2 | × | V₆, V₈ | V₁₁ | fh |
| 3 | − | V₁₀, V₁₁ | V₁₂ | ei − fh |
| 4 | × | V₁, V₁₂ | V₁₃ | a(ei − fh) |
| 5 | × | V₄, V₉ | V₁₄ | di |
| 6 | × | V₆, V₇ | V₁₅ | fg |
| 7 | − | V₁₄, V₁₅ | V₁₆ | di − fg |
| 8 | × | V₂, V₁₆ | V₁₇ | b(di − fg) |
| 9 | × | V₄, V₈ | V₁₈ | dh |
| 10 | × | V₅, V₇ | V₁₉ | eg |
| 11 | − | V₁₈, V₁₉ | V₂₀ | dh − eg |
| 12 | × | V₃, V₂₀ | V₂₁ | c(dh − eg) |
| 13 | − | V₁₃, V₁₇ | V₂₂ | a(ei − fh) − b(di − fg) |
| 14 | + | V₂₂, V₂₁ | V₂₃ | the signed volume |

The input columns V₁ to V₉ hold a to i. Run on 500 random integer triples (LIT). Known-bad: with operation 14 changed to subtraction, the table fails (LIT).

## Chapter 6 · The Tesseract

A fourth independent direction turns the cube into the tesseract, which can be counted exactly and only ever seen in projection.

### 6.1 The Fourth Direction

Nothing in the algebra of Chapters 4 and 5 stops at three. A fourth vector independent of the first three spans a four-dimensional box, and its signed hypervolume is a 4 × 4 determinant. The tesseract is the cube of this new space: four equal, mutually perpendicular edges.

### 6.2 Sixteen Vertices

The tesseract is the product of four intervals. Its vertices are named by four binary digits, so there are 2⁴ = 16 of them. In the laboratory’s centred picture each coordinate is −1 or +1, so the edge length is 2 and the hypervolume is 2⁴ = 16. The unit tesseract, with edge 1, has hypervolume 1.

### 6.3 Counting Faces

A face of dimension k is made by letting k coordinates vary and fixing the other 4 − k at an endpoint. Choose which coordinates vary, then choose the endpoints:

```latex
N(k) = 2^{4-k}\binom{4}{k}
```

That gives 16 vertices, 32 edges, 24 squares, 8 cubes and 1 tesseract.

### 6.4 The Alternating Count

Alternate the signs over the boundary: 16 − 32 + 24 − 8 = 0. For the cube’s surface the same count gave 2. The boundary of the tesseract is a three-dimensional sphere, and for odd-dimensional spheres this alternating sum is 0. The number tells you the shape of the boundary without a picture.

### 6.5 Edges Flip One Bit

Two vertices share an edge when their names differ in one digit. Each vertex has four digits to flip, so four edges meet there. Walking an edge changes one coordinate and keeps the rest, the same rule that built the square and the cube, now with one more digit.

### 6.6 Rotation Happens in Planes

In three dimensions a rotation seems to turn about an axis. In four dimensions there is no single axis. A rotation turns one plane and can leave the perpendicular plane fixed. There are six coordinate planes: xy, xz, xw, yz, yw, zw, one for each pair of the four directions.

### 6.7 One Plane at a Time

A rotation by angle θ in the plane of coordinates a and b sends

```latex
(a, b) \mapsto (a\cos\theta - b\sin\theta,\; a\sin\theta + b\cos\theta)
```

and leaves the other two coordinates alone. Expanding the squares shows a² + b² is unchanged. Rotating by −θ undoes it. A composition of such rotations preserves length and has determinant +1.

### 6.8 Double Rotation

Four dimensions allow something three cannot: turning two perpendicular planes at once, xy and zw together. When both turn at the same rate, every point moves on a great circle and no point except the centre stays put. These equal double rotations lead directly to the linked circles of Chapter 8.

### 6.9 Perspective From the Fourth Direction

The laboratory first rotates in a chosen four-dimensional plane, then projects to three dimensions by scaling (x, y, z) by 4/(4 − w). The centred vertices have length 2, so w never exceeds 2 and the denominator is at least 2, even after rotation. A second, fixed projection takes three dimensions to the screen. Lengths and angles in the picture need not match the originals.

### 6.10 Space Is Not Time

The fourth coordinate here is a spatial direction, not time. Time in the laboratory is the index of an observation, kept in the record. The native regression covers 16 vertices, 6 planes and 360 whole-degree angles, 34,560 configurations, checking length preservation, inverse recovery and finite projection. These are floating-point checks with a tolerance of 10⁻¹²; they support the exact algebra and do not replace it.

### 6.11 The Record

The tesseract is study GA-006. The 34,560-configuration regression is stated in the repository (AMBER: not rerun for this manuscript). The face counts and the alternating sum in §6.3 and §6.4 are exact. Receipts store the rotation plane and the integer angle, not the picture, in a separate GA-006 chain. Native replay of that chain, persistence and outside custody are still outstanding.

### 6.12 Toddler Corner

A dot slides and makes a line. A line slides and makes a square. A square slides and makes a box. Now imagine the box sliding in a direction that isn’t left, right, up, down, forward or back: a brand new direction. That makes a tesseract. We can’t see that direction, so we look at its shadow, a box inside a box with their corners joined. The shadow wobbles when it turns, but the real shape never changes.

### 6.13 Seed Poem · 3 / 6 / 9

*Dimension preserves relationship.*

*Four directions unfold through complementary planes.*

*Every projection reveals geometry without exhausting its ancestral structure.*

### Note F · Upon the Tesseract

The Engine cannot see four dimensions, and it need not. It is given four numbers, the counts of vertices, edges, squares and cubes, and asked only to combine them with alternating signs. That the answer is nothing is a fact about the shape of the boundary, discovered by a machine that knows nothing of shapes. This is the Engine at its most characteristic: it operates on symbols, and the meaning is ours.

| Op | Nature | Acted upon | Receives | Statement of result |
| --- | --- | --- | --- | --- |
| 1 | − | V₁, V₂ | V₅ | 16 − 32 = −16 |
| 2 | + | V₅, V₃ | V₆ | −16 + 24 = 8 |
| 3 | − | V₆, V₄ | V₇ | 8 − 8 = 0 |

The input columns hold the counts N(0) to N(3) of §6.3: 16, 32, 24, 8. Run (LIT).

## Chapter 7 · The Toroid

A line that returns to its start becomes a circle, a circle swept around a circle becomes a torus, and the torus is the hinge of the book.

### 7.1 The Line Returns

Every chapter so far has moved outward along new directions. Here the movement turns. Take a line and join its ends: the coordinate along it becomes an angle, measured modulo a full turn. Nothing is lost and nothing new is added, yet the space is different. On a circle you can walk forever and arrive back where you started.

### 7.2 The Ring Torus

A ring torus is made by sweeping a circle of radius r around an axis in its own plane, at distance R from its centre, with R > r > 0. The condition R > r keeps the swept circle from touching the axis, so the surface has a hole through its middle and never crosses itself.

### 7.3 Two Angles

Every point on the surface is reached by two angles, u around the axis and v around the tube:

```latex
P(u,v) = \big((R + r\cos v)\cos u,\; (R + r\cos v)\sin u,\; r\sin v\big)
```

Both angles repeat every full turn. The surface is two-dimensional, though it sits in three coordinates.

### 7.4 The Equation of the Surface

Let ρ = √(x² + y²), the distance from the axis. Every point of the surface satisfies

```latex
(\rho - R)^2 + z^2 = r^2
```

In each half-plane through the axis, the surface is a circle of radius r centred at distance R. Because R > r, ρ stays positive: no point of the surface lies on the axis.

### 7.5 Two Cycles That Do Not Cancel

The torus has two independent ways to loop: once around the hole and once around the tube. Neither loop can be shrunk to a point, and neither can be turned into the other. Cut the surface along both and it unrolls into a flat rectangle whose opposite edges, glued back together, remake the torus. Every later chapter that loops, links or returns builds on these two cycles.

### 7.6 Area

The derivatives of P in u and v are perpendicular, with lengths R + r cos v and r. The patch they span has area r(R + r cos v) per unit of each angle. Integrating over both full turns removes the cosine term:

```latex
A = \int_0^{2\pi}\!\!\int_0^{2\pi} r(R + r\cos v)\,du\,dv = 4\pi^2 R r
```

The area equals the tube’s circumference, 2πr, times the distance its centre travels, 2πR.

## Interlude · The Seven Lines

At the center of the book stands the smallest geometry in which any two points share exactly one line: seven points, seven lines.

The first half of the book counted directions one at a time: zero, one, two, three, four. The second half is built on a different number. Seven is the number of imaginary directions in the largest algebra where every nonzero element can be divided by, and the pattern that organises those seven directions is a small drawing with seven points and seven lines.

Write the numbers 1 to 7 in binary, using three digits: 001 to 111. Call three of them a line when they cancel under bitwise exclusive-or, the rule where 1 and 1 make 0. For example 3, 5 and 6 are 011, 101 and 110, and 011 ⊕ 101 = 110. There are exactly seven such lines. Every line holds three points, every point lies on three lines, any two points lie on exactly one common line, and any two lines meet in exactly one point.

This is the Fano plane, the projective plane over the field with two elements. Its points are the seven nonzero vectors of a three-dimensional space where 1 + 1 = 0, and its lines are the two-dimensional subspaces. It has 168 symmetries, the invertible 3 × 3 matrices over that field, and no smaller arrangement of points and lines has the same incidence rules.

The geometry that closes the book adds one more thing: each line gets a direction, read as a sign. The signed triples used by the laboratory are these:

| Line | Points (binary) | Sign |
| --- | --- | --- |
| 1 2 3 | 001 010 011 | + |
| 1 4 5 | 001 100 101 | + |
| 1 6 7 | 001 110 111 | + |
| 2 4 6 | 010 100 110 | + |
| 2 5 7 | 010 101 111 | − |
| 3 4 7 | 011 100 111 | − |
| 3 5 6 | 011 101 110 | − |

Read each signed line as a rule of multiplication among three imaginary units: the first times the second gives the third, with the given sign, and reversing the order reverses the sign. Seven such rules, one per line, define the octonions. They define the seven-dimensional cross product and the three-form φ of Chapter 13 as well. The incidence rules guarantee that every pair of units has exactly one product rule; the signs decide whether the result is consistent.

That is why the Interlude sits here. Chapter 7 closes a line into a circle and a circle into a torus. Chapter 8 links circles inside the three-sphere, Chapter 9 multiplies by quaternions, which are one line of this drawing taken on its own. Chapter 13 uses all seven lines at once.

The seven triples in the table are exactly the exclusive-or triples (LIT: checked line by line for this manuscript). The signs are those of the repository’s exceptional study GA-026, and GA-027’s verifier flips one of them, the sign of line 3 5 6, and shows that the identity of Chapter 13 then fails (LIT: rerun, 2,984 checks, 0 failed, identical to the committed receipt).

For the youngest reader: draw a triangle with a dot at each corner, a dot in the middle of each side and one dot in the very center, seven dots. Now draw the three sides, the three lines from each corner through the center, and one circle through the three side dots. That’s seven lines, and every line goes through exactly three dots. Any two dots you pick, there’s exactly one line that joins them. It’s the smallest perfect friendship drawing there is.

### Note N · Upon the Seven Lines

Here the Engine is asked to do what it was never built for. Its four operations are addition, subtraction, multiplication and division; the rule of the seven lines is exclusive-or, the arithmetic in which one and one make nothing. Let the Engine be supposed to possess this fifth operation, and the whole Interlude becomes seven cards. Each card combines the first two points of a line, and the statement is that the result is the third.

| Op | Nature | Acted upon | Receives | Statement of result |
| --- | --- | --- | --- | --- |
| 1 | ⊕ | V₁, V₂ | V₈ | 3 = V₃ |
| 2 | ⊕ | V₁, V₄ | V₉ | 5 = V₅ |
| 3 | ⊕ | V₁, V₆ | V₁₀ | 7 = V₇ |
| 4 | ⊕ | V₂, V₄ | V₁₁ | 6 = V₆ |
| 5 | ⊕ | V₂, V₅ | V₁₂ | 7 = V₇ |
| 6 | ⊕ | V₃, V₄ | V₁₃ | 7 = V₇ |
| 7 | ⊕ | V₃, V₅ | V₁₄ | 6 = V₆ |

The input columns V₁ to V₇ hold the points 1 to 7. All seven statements hold, and the seven lines between them contain all 21 pairs of points, each exactly once (LIT). Known-bad: with line 3 5 6 replaced by 2 5 6, the table fails (LIT). The operation ⊕ is an addition to the Engine; the original had no such card.

### 7.7 Volume

The solid torus encloses volume

```latex
V = 2\pi^2 R r^2
```

The cross-section is a disk of area πr², and its centre travels a circle of length 2πR. Their product is the volume, because the disk’s first moment about the axis equals R times its area: the inner half is carried a shorter way and the outer half a longer way, and the two differences cancel.

### 7.8 Curvature That Sums to Zero

The outer rim of the torus curves like a sphere, bending the same way in both directions. The inner rim, around the hole, curves like a saddle. Positive curvature outside and negative curvature inside cancel exactly: the total curvature of a torus is zero. That zero is the same number as the torus’s alternating count of vertices, edges and faces, by a theorem that ties curvature to shape.

### 7.9 The Periodic Mesh

Sample the torus with m points around the hole and n around the tube, wrapping both indices, with m, n ≥ 3. The mesh has mn vertices, 2mn edges and mn four-sided faces, so vertices minus edges plus faces is 0. The laboratory’s 48 × 36 mesh has 1,728 vertices, 3,456 edges and 1,728 faces. The mesh is a sampled picture of the surface, not the continuous surface itself.

### 7.10 Four Circles Through Every Point

Through each point of a ring torus pass four circles lying entirely on the surface: one around the tube, one around the hole, and two tilted circles that wind once around each. The tilted ones, called Villarceau circles, cut the torus along a plane that touches it at two points. They are the first sign of the linked circles in Chapter 8, where a torus sitting inside the three-sphere is filled entirely by such circles.

### 7.11 The Record

The ring torus is study GA-007. The repository’s native check compares both periodic seams and the surface equation over nine radius pairs and 48 × 36 angles, and a separate quadrature checks the area formula (AMBER: not rerun for this manuscript). Area, volume and the mesh counts are derived in the text. Receipts store both radii in integer tenths; the viewing rotation is presentation only and is not recorded. These are statements about a mathematical torus, not a model of any physical system.

### 7.12 Toddler Corner

Take a long piece of play dough and roll it into a snake. Now bend the snake around until its nose touches its tail and squish them together. You made a doughnut. An ant walking on the doughnut can go around the outside, or around through the hole, and either way it ends up right back where it started. The doughnut is where the book turns around and starts coming home.

### 7.13 Seed Poem · 3 / 6 / 9

*Recurrence becomes surface.*

*Two periodic directions preserve continuous relationships.*

*Geometry returns through complementary cycles without erasing its ancestry.*

### Note G · Upon the Toroid, at the Centre

Note G stands at the centre of this book. In the original notes it was the last and longest, the place where the Engine was first given a whole problem, the Bernoulli numbers, to carry through from beginning to end. Here it is given the ring. Observe that one intermediate result, V₆ = π²Rr, serves both the area and the volume: the Engine computes it once and draws on it twice, which is economy of the kind the notes most admired.

| Op | Nature | Acted upon | Receives | Statement of result |
| --- | --- | --- | --- | --- |
| 1 | × | V₁, V₁ | V₄ | π² |
| 2 | × | V₄, V₂ | V₅ | π²R |
| 3 | × | V₅, V₃ | V₆ | π²Rr |
| 4 | × | V₆, 4 | V₇ | 4π²Rr, the area |
| 5 | × | V₆, V₃ | V₈ | π²Rr² |
| 6 | × | V₈, 2 | V₉ | 2π²Rr², the volume |

The input columns hold V₁ = π, V₂ = R, V₃ = r. Run for (R, r) = (3, 1), (5, 2) and (10, 0.5) against §7.6 and §7.7 (LIT).

### Note G, Continued · The Mesh as a Cycle

The Bernoulli table of the original Note G was not a sum but a procedure that returned upon itself. To do the ring justice, the Engine is now given the periodic mesh of §7.9 and builds it one ring at a time. Four cards make one pass: add a ring’s vertices, its edges and its faces, and count down the rings still to come. The pass repeats m times. When the counter reaches nothing, two final cards combine the totals, and the result is the nothing of a surface with two cycles.

| Op | Nature | Acted upon | Receives | Statement of result |
| --- | --- | --- | --- | --- |
| 1 | × | V₂, 2 | V₇ | 2n, the edges added by one ring |
| 2 | + | V₁, 0 | V₆ | m, the rings to come |
| 3 | + | V₃, V₂ | V₃ | vertices so far, n more |
| 4 | + | V₄, V₇ | V₄ | edges so far, 2n more |
| 5 | + | V₅, V₂ | V₅ | faces so far, n more |
| 6 | − | V₆, 1 | V₆ | one ring fewer to come |
| 7 | − | V₃, V₄ | V₈ | V − E |
| 8 | + | V₈, V₅ | V₉ | V − E + F = 0 |

The input columns hold V₁ = m and V₂ = n, with V₃, V₄ and V₅ starting at 0. Operations 3 to 6 form a cycle, repeated m times. For the laboratory’s 48 × 36 mesh the columns end at 1,728 vertices, 3,456 edges, 1,728 faces and 0, matching §7.9. Run for (m, n) = (3, 3), (5, 4), (48, 36) and (100, 7) (LIT). Known-bad: with one pass of the cycle dropped, the counts fail (LIT).

## Chapter 8 · The Hopf Link

The three-sphere can be filled completely with circles, and every two of those circles are linked exactly once.

### 8.1 The Three-Sphere

The circle is the set of points at distance 1 from a centre in the plane; the ordinary sphere is the same in space. The three-sphere is the same again one dimension up: points (z₁, z₂) of two complex numbers, four real coordinates, with |z₁|² + |z₂|² = 1. It is three-dimensional, curved, finite and without edge, and it is the boundary of the tesseract’s round cousin.

### 8.2 Turning Both Coordinates at Once

Multiply both coordinates by the same unit complex number e^(iθ). The point (z₁, z₂) moves to (e^(iθ)z₁, e^(iθ)z₂) and stays on the three-sphere. As θ runs through a full turn, the point traces a great circle. This is the equal double rotation of §6.8: the xy plane and the zw plane turning together at the same rate.

### 8.3 The Hopf Map

The circle traced in §8.2 keeps one quantity fixed: the ratio z₁/z₂. That ratio is a point of the extended complex plane, which is a sphere. Sending each point of the three-sphere to its ratio defines the Hopf map:

```latex
S^3 \to S^2, \qquad (z_1, z_2) \mapsto z_1 / z_2
```

Each point of the ordinary sphere has a whole circle above it.

### 8.4 Filled With Circles

The circles above different points never meet, and together they fill the three-sphere with nothing left over. The three-sphere is a family of circles laid out over an ordinary sphere. Locally it looks like a sphere times a circle; globally it does not, because the circles twist around each other as they go.

### 8.5 Every Two Circles Link Once

Take any two of these circles. Each passes once through any disk spanned by the other. Their linking number is 1. This holds for every pair, however close or far apart their points below. A pair of circles linked once, like two rings of a chain, is called a Hopf link.

### 8.6 Tori of Circles

The circles above a circle of latitude on the sphere form a torus. Above the equator lies the Clifford torus, |z₁| = |z₂| = 1/√2, which is flat: its two radii are equal, and inside the three-sphere it carries no curvature of its own. The three-sphere is a stack of nested tori, shrinking to a single circle at each pole.

### 8.7 The Picture in Ordinary Space

Stereographic projection carries the three-sphere, minus one point, onto ordinary three-dimensional space. Circles map to circles, except the one through the missing point, which becomes a straight line. The nested tori become ring tori around that line, and each is covered by tilted circles, the Villarceau circles of §7.10. The torus of Chapter 7 was already a slice of this picture.

### 8.8 Counting a Link

The linking number of two closed curves counts, with signs, how many times one crosses through a surface spanned by the other. It can also be computed by an integral over both curves at once, and the answer is always a whole number. Two loops can be wrapped and stretched in any way; as long as neither passes through the other, the number does not change.

### 8.9 A Map That Cannot Be Undone

The Hopf map cannot be deformed into a map that sends everything to one point. The linking of its circles is the obstruction: a deformation would have to unlink them, which requires cutting. Maps from the three-sphere to the sphere are classified by a single whole number, and the Hopf map has number 1. It is the simplest of them that cannot be undone.

### 8.10 What Links and What Does Not

Not every pair of loops in space is linked. Two separate rings lying side by side have linking number 0. Two loops can also be tangled and still have linking number 0, so the number is a test that can say yes for certain and cannot always say no. The Hopf circles are the clean case: every pair, once, with the same sign.

### 8.11 The Record

The repository holds chambers for the Hopf fibration, for Hopf linking and for a noble Hopf study (AMBER: present in the repository, contents not rerun for this manuscript). The statements in §8.1 to §8.10 are standard results of topology, presented here without full proofs. The proofs that every fibre is a great circle and that the fibres are disjoint follow from §8.2 and §8.3 in a few lines.

### 8.12 Toddler Corner

Take two rubber bands and hook one through the other, so they hold hands. You can stretch them, twist them, wave them around, and they still hold hands. To pull them apart you’d have to snip one. Now imagine a magic ball filled completely with rubber bands, and every single band holds hands with every other band, exactly once. That’s what this chapter is about.

### 8.13 Seed Poem · 3 / 6 / 9

*Circles hold hands.*

*Every fiber passes once through another.*

*Linking survives every stretch, since nothing is ever cut.*

### Note H · Upon the Hopf Link

The Engine knows nothing of spheres, yet it can be set to carry a point of the three-sphere down to the ordinary sphere. Four columns go in, the real and imaginary parts of z₁ = a + bi and z₂ = c + di. Three come out, x, y and z, and they always lie at distance one from the centre when the four did. Every point that differs only by turning both complex numbers together comes out the same: that lost turn is the circle of §8.2.

| Op | Nature | Acted upon | Receives | Statement of result |
| --- | --- | --- | --- | --- |
| 1 | × | V₁, V₃ | V₅ | ac |
| 2 | × | V₂, V₄ | V₆ | bd |
| 3 | + | V₅, V₆ | V₇ | ac + bd |
| 4 | × | V₇, 2 | V₈ | x = 2(ac + bd) |
| 5 | × | V₂, V₃ | V₉ | bc |
| 6 | × | V₁, V₄ | V₁₀ | ad |
| 7 | − | V₉, V₁₀ | V₁₁ | bc − ad |
| 8 | × | V₁₁, 2 | V₁₂ | y = 2(bc − ad) |
| 9 | × | V₁, V₁ | V₁₃ | a² |
| 10 | × | V₂, V₂ | V₁₄ | b² |
| 11 | × | V₃, V₃ | V₁₅ | c² |
| 12 | × | V₄, V₄ | V₁₆ | d² |
| 13 | + | V₁₃, V₁₄ | V₁₇ | \|z₁\|² |
| 14 | + | V₁₅, V₁₆ | V₁₈ | \|z₂\|² |
| 15 | − | V₁₇, V₁₈ | V₁₉ | z = \|z₁\|² − \|z₂\|² |

Statement: x² + y² + z² = (V₁₇ + V₁₈)², which is 1 on the three-sphere. Run on 500 random integer points, exactly (LIT). Known-bad: with operation 7 changed to addition, the statement fails (LIT).

## Chapter 9 · Quaternions and Spinors

One line of the Fano plane, taken alone, is the algebra of rotation in three dimensions, and it turns twice before it comes home.

### 9.1 One Line of the Seven

Take a single signed line of the Interlude, say 1 2 3, and call its points i, j and k. Add the real number 1. The result is a four-dimensional number system, the quaternions, with elements a + bi + cj + dk. Every line of the Fano plane gives a copy of it; the octonions of Chapter 13 are seven such copies woven together.

### 9.2 The Rules

The quaternions are fixed by one line of rules:

```latex
i^2 = j^2 = k^2 = ijk = -1
```

From these, ij = k, jk = i and ki = j, while reversing any pair reverses the sign: ji = −k. Order matters. The Interlude’s rule of a directed line is exactly this.

### 9.3 What Survives and What Does Not

Quaternion multiplication is not commutative, but it is associative: (pq)r = p(qr). Every nonzero quaternion has an inverse. The length of a product is the product of the lengths, |pq| = |p||q|. Written out in coordinates, that last fact says a product of two sums of four squares is itself a sum of four squares.

### 9.4 Unit Quaternions Are the Three-Sphere

Quaternions of length 1 satisfy a² + b² + c² + d² = 1. That is the three-sphere of Chapter 8, now with a multiplication on it. Multiplying unit quaternions keeps them unit, so the three-sphere is a group. Of all spheres, only the circle and the three-sphere carry a continuous group multiplication.

### 9.5 Rotating Space

Write a vector of ordinary space as a pure quaternion v = xi + yj + zk. For a unit quaternion q = cos θ + n sin θ, with n a unit pure quaternion, the map

```latex
v \mapsto q\,v\,q^{-1}
```

rotates v by the angle 2θ about the axis n. Lengths are kept, orientation is kept, and every rotation of space arises this way.

### 9.6 Two for One

The quaternions q and −q give the same rotation, because the two signs cancel in q v q⁻¹. Each rotation of space corresponds to exactly two unit quaternions, opposite points of the three-sphere. The three-sphere covers the space of rotations twice over.

### 9.7 The 720-Degree Return

Turn θ from 0 to π and q goes from 1 to −1, while the rotation it describes goes through a full 360° and returns to the identity. The rotation is home; the quaternion is not. Only a second full turn, θ from π to 2π, brings q back to 1. A full turn of space is a half turn of the three-sphere.

### 9.8 Spinors

A spinor is an object that transforms by q rather than by the rotation q v q⁻¹. Rotate it 360° and it changes sign. Rotate it 720° and it returns. A belt held at both ends shows the same thing: one full twist of the buckle cannot be undone by moving the buckle around without turning it, and two full twists can.

### 9.9 Clifford’s Algebra

There is a way to build all of this from vectors alone. Let directions multiply with the rules e² = 1 for each unit direction and e₁e₂ = −e₂e₁ for perpendicular ones. The products of two directions, e₂e₃, e₃e₁ and e₁e₂, are the oriented planes of Chapters 4 and 6, and each squares to −1. They multiply as i, j and k do, once their signs are chosen to match: (e₂e₃)(e₃e₁) = −e₁e₂, so one of the three takes a minus sign. Quaternions are the algebra of oriented planes in three-dimensional space.

### 9.10 Composition Without Lock

To do one rotation after another, multiply their quaternions. There are no angles to accumulate and no orientation where two axes line up and a degree of freedom is lost. To pass smoothly between two orientations, follow the great circle between their quaternions on the three-sphere. Rotation becomes walking on a sphere.

### 9.11 The Record

The repository holds chambers for quaternions, spinors, Clifford algebra, unitary maps and a noble quaternion study (AMBER: present in the repository, not rerun for this manuscript). The rules in §9.2 to §9.7 are proved by direct multiplication and are standard. The claim in §9.4 about which spheres carry a group multiplication is a known theorem, stated here without proof.

### 9.12 Toddler Corner

Hold a cup of water flat on your hand and turn your hand all the way around under your arm, without spilling. One full turn, and your arm is twisted up in a knot. Keep going, the same way, one more full turn, and your arm comes back untwisted. Some things need two turns to get home, not one. That’s a spinor.

### 9.13 Seed Poem · 3 / 6 / 9

*Turning needs two.*

*One full turn returns the opposite.*

*Only a second turn brings every spinor truly home.*

### Note I · Upon Quaternions and Spinors

The quaternion holds half the angle; the rotation it performs holds the whole. The Engine makes this visible in five operations: given the cosine and sine of θ, it returns the cosine and sine of 2θ, the angle through which the vector actually turns. The spinor of §9.8 is the column that has not yet been squared, and so still remembers which of its two turns it is on.

| Op | Nature | Acted upon | Receives | Statement of result |
| --- | --- | --- | --- | --- |
| 1 | × | V₁, V₁ | V₃ | cos²θ |
| 2 | × | V₂, V₂ | V₄ | sin²θ |
| 3 | − | V₃, V₄ | V₅ | cos 2θ |
| 4 | × | V₁, V₂ | V₆ | cosθ sinθ |
| 5 | + | V₆, V₆ | V₇ | sin 2θ |

The input columns hold V₁ = cos θ and V₂ = sin θ from q = cos θ + k sin θ; the vector (1, 0, 0) goes to (V₅, V₇, 0). Run for five angles, including θ = π, where q = −1 and the rotation is the identity (LIT).

## Chapter 10 · The Noble Spectra

The light an atom gives off is a list of the energy steps its electrons may take, and the noble gases give the cleanest lists.

### 10.1 Light as a Record

An electron bound to an atom can occupy only certain energies. When it drops from one to a lower one, the difference leaves as a single photon. The atom does not glow in every color; it glows in a set of sharp lines, one for each allowed step. A spectrum is a record of the atom’s internal geometry, written in light.

### 10.2 Why Noble

Helium, neon, argon, krypton, xenon and radon have their outer shells exactly full. A full shell is hard to disturb and has no strong reason to bond. Helium holds its electrons more tightly than any other element: removing one takes about 24.59 electronvolts. These gases rarely combine with anything, so their light is the light of single atoms, unblurred by chemistry.

### 10.3 Lines, Not Colors

The energy of a photon fixes its frequency and its wavelength:

```latex
E = h\nu = \frac{hc}{\lambda}
```

A discrete set of energy steps therefore produces a discrete set of wavelengths. Seen through a prism, a glowing noble gas is not a smear but a barcode.

### 10.4 Found in the Sun First

Helium’s brightest visible line sits near 587.6 nanometres, in the yellow. That line was seen in the spectrum of the sun before the element was found on Earth, and the element was named for the sun. A line is evidence of an atom even when the atom cannot be held.

### 10.5 Neon’s Red

Neon’s familiar orange-red comes from a cluster of strong lines, the brightest near 640 nanometres. The color the eye reports is a blend; the spectrum shows the separate lines inside it. A sign that looks like one color is many exact wavelengths at once.

### 10.6 How Wide a Line Is

No line is infinitely thin. An excited state lives for a finite time, which gives the line a natural width with a Lorentzian shape. Atoms moving toward and away from the observer shift the light by different amounts, giving a Gaussian Doppler width that grows with temperature and shrinks with atomic mass. The two combine by convolution into the Voigt profile.

### 10.7 Lines and Oscillations

A sharp line in frequency is a long, steady oscillation in time; a broad line is a short or quickly fading one. The two descriptions are Fourier transforms of each other. An interferometer measures the oscillation directly, by splitting light and recombining it over a range of path differences, and recovers the spectrum by transforming back.

### 10.8 Motion in the Light

A source moving toward the observer has its lines shifted to shorter wavelengths, and one moving away to longer. The fractional shift is close to the speed divided by the speed of light, for speeds much smaller than light’s. A known line seen at the wrong wavelength reports the speed of whatever emitted it.

### 10.9 Isotopes

Atoms of the same element with different numbers of neutrons give almost the same lines, shifted by tiny amounts that depend on the nuclear mass and size. Neon, for instance, has stable isotopes of mass 20, 21 and 22. Resolving these isotope shifts separates atoms that chemistry cannot tell apart.

### 10.10 How Well a Line Can Be Known

The centre of a line can be found more precisely than its width, by averaging many photons. Roughly, the uncertainty in the centre falls as the width divided by the square root of the number of photons counted. Two spectra can also be compared as distributions: their relative entropy is never negative and is zero only when the two are identical.

### 10.11 The Record

The repository holds a long noble series: spectra, harmonics, Fourier, Doppler, Voigt, interferometry, isotope spectra, Fisher information, relative entropy, ionization and more (AMBER: present in the repository, not rerun for this manuscript). The numerical values in this chapter, 24.59 eV, 587.6 nm and about 640 nm, are standard reference values, not measured here (AMBER). The relations in §10.3, §10.6 to §10.8 and §10.10 are standard physics, stated without derivation.

### 10.12 Toddler Corner

Shine light through a glass prism and you get a rainbow. Now shine the light from a glowing balloon of helium gas through the same prism. You don’t get a whole rainbow, you get a few bright stripes, like a barcode on a cereal box. Every kind of gas has its own barcode. Scientists once found helium’s barcode in sunlight, before anyone had ever found helium on Earth.

### 10.13 Seed Poem · 3 / 6 / 9

*Light remembers structure.*

*Each line names one allowed leap.*

*Width tells heat, shift tells motion, spacing tells mass.*

### Note J · Upon the Noble Spectra

The Engine operates on numbers, but nothing restricts the meaning of the numbers it is given. Supplied with the product of Planck’s constant and the speed of light, and with the wavelength of helium’s yellow line, it returns the energy of a single photon of that light. One division joins a measured color to the energy step inside an atom. The notes foresaw exactly this: an engine whose operations might act on anything whose relations can be expressed in symbols.

| Op | Nature | Acted upon | Receives | Statement of result |
| --- | --- | --- | --- | --- |
| 1 | ÷ | V₁, V₂ | V₃ | E = hc/λ ≈ 2.110 eV |

The input columns hold V₁ = hc ≈ 1239.84 eV·nm and V₂ = 587.6 nm. The division is run (LIT); the two constants are standard reference values (AMBER).

## Chapter 11 · Foam

Foam is many cells sharing walls, and its shape follows from two rules: spend as little wall as possible, and let walls meet only in fixed ways.

### 11.1 Cells That Share

A single bubble is a sphere. Two bubbles pressed together share a wall. A foam is thousands of cells, each wall belonging to two of them. The geometry of foam is the geometry of sharing: every wall is counted twice, and every saving of area by one cell is a saving for its neighbour.

### 11.2 Least Area

A soap film pulls itself as small as it can. For a given set of enclosed volumes, the films settle where their total area is least. The pressure inside a curved film exceeds the pressure outside, and curvature balances pressure differences between neighbours. Flat walls mean equal pressures on both sides.

### 11.3 How Walls Meet

Stable soap films obey two rules of meeting. Films meet only three at a time, along an edge, at angles of 120°. Edges meet only four at a time, at a point, at angles of about 109.47°, the angle whose cosine is −1/3. No other junctions survive. Every stable foam, however disordered, is built from these two.

### 11.4 Six on Average

In a flat foam where three walls meet at every corner, count corners V, walls E and cells F. Each corner touches three walls and each wall has two ends, so 3V = 2E. For a large foam, V − E + F is close to 1, so F is close to V/2. The average number of sides per cell is 2E/F, which tends to 6.

### 11.5 Who Grows and Who Shrinks

Gas slowly passes through the walls of a flat foam, from high pressure to low. The area of a cell with n sides changes at a rate proportional to n − 6. Cells with more than six sides grow; cells with fewer shrink and vanish; six-sided cells hold steady. The foam coarsens, with fewer and larger cells, in a way fixed by counting sides alone.

### 11.6 The Honeycomb

To divide a flat surface into cells of equal area with the least total wall length, use regular hexagons. Bees build this; it has also been proved. The hexagon is where the average of §11.4 and the best possible shape agree: six sides, every corner at 120°, every wall straight.

### 11.7 Filling Space

In three dimensions the question is harder. Which cells of equal volume fill space with the least total wall area? A single shape, a slightly curved truncated octahedron with 14 faces, was long thought best. A structure using two different cell shapes was later found to use about 0.3% less area. No arrangement has yet been proved optimal.

### 11.8 Disorder as Spread

A perfect honeycomb has every cell six-sided. A real foam has a spread of side numbers around the average of six. The width of that spread measures disorder. As a foam coarsens, the spread settles into a steady shape, so a young foam and an old foam can be told apart by counting sides, not by measuring size.

### 11.9 Foam on a Torus

On a torus, vertices minus edges plus faces is exactly 0, not approximately. With three walls at every corner, 3V = 2E still holds, so F = E − V = V/2 exactly, and the average number of sides is exactly 6. On a sphere the same count gives an average just below 6: the six-sided deficits always add up to 12, which is why a ball of hexagons needs twelve pentagons.

### 11.10 Picture and Physics

The repository uses foam as a picture for many things: horizons, entropy, time, instability. Those uses are models. The rules in §11.2 to §11.9 are statements about soap films and counting on surfaces. Whether a physical system behaves like a foam has to be shown for that system; the geometry does not show it automatically.

### 11.11 The Record

The repository holds chambers on geometric, diatomic, toroidal, temporal and Lyapunov foam and on foam entropy and horizons (AMBER: present in the repository, not rerun for this manuscript). The counting results of §11.4 and §11.9 are derived in the text. The meeting rules, the n − 6 law and the honeycomb result are established results, stated without proof here. The 0.3% figure in §11.7 is approximate (AMBER).

### 11.12 Toddler Corner

Blow lots of bubbles into a dish so they squish together. Look closely: where walls meet, there are always exactly three walls, never four, and they spread out evenly like a peace sign. Count the sides of the bubbles. Some have five, some seven, but if you count them all and share them out fairly, it comes out to about six each. Bees knew this all along.

### 11.13 Seed Poem · 3 / 6 / 9

*Walls meet thrice.*

*Every bubble shares what it spends.*

*On a doughnut the cells average exactly six sides.*

### Note K · Upon Foam

The Engine counts walls without ever seeing a bubble. Given only the number of corners in a foam on a torus, where three walls meet at every corner, it deduces the number of walls, then the number of cells, then the average number of sides, and the last column always reads six. Change the number of corners as you please; the answer does not move, because it was never a property of the size of the foam.

| Op | Nature | Acted upon | Receives | Statement of result |
| --- | --- | --- | --- | --- |
| 1 | × | V₁, 3 | V₂ | 3V, wall ends meeting at corners |
| 2 | ÷ | V₂, 2 | V₃ | E = 3V/2, walls |
| 3 | − | V₃, V₁ | V₄ | F = E − V, cells on a torus |
| 4 | × | V₃, 2 | V₅ | 2E, wall sides counted cell by cell |
| 5 | ÷ | V₅, V₄ | V₆ | 6, the average number of sides |

The input column holds V₁ = V, the number of corners. Run in exact fractions for V = 2, 10, 1000 and 123,456 (LIT).

## Chapter 12 · Custody and Witness

A record can show that it has been changed; only independent witnesses can show that it is true.

### 12.1 What a Record Is For

Every chapter so far ended with a record. Chapter 1 kept the operands that a zero would have erased. Chapter 2 kept indices that equal values would have merged. Chapter 3 separated what could be reconstructed from what did happen. This chapter asks what any record can prove, and what it cannot.

### 12.2 The Digest

A cryptographic hash turns any input into a short fixed-length digest, 32 bytes for SHA-256. Change one bit of the input and the digest changes unpredictably. Finding two inputs with the same digest is believed to be infeasible. The digest is a fingerprint: it identifies content without revealing or storing it.

### 12.3 The Chain

Put the previous receipt’s digest inside each new receipt, then hash the new receipt. Each digest now depends on everything before it. Alter any receipt, and its digest changes, which changes the next, and so on to the end. A chain makes alteration visible to anyone who holds a later digest.

### 12.4 What a Chain Cannot Prove

A chain cannot stop someone from rebuilding it whole: change an early receipt, recompute every digest after it, and the new chain is internally perfect. A chain does not say who wrote it or when. It shows consistency, not authenticity. The repository says this plainly at every step, and it is the most important sentence in this chapter.

### 12.5 Separate Domains

Each study in the laboratory labels its receipts with its own domain, GA-001, GA-002 and so on, inside the hashed bytes. A Fibonacci receipt can never be read as an area receipt, even if the numbers happen to coincide. Meaning is fixed at the moment of recording, not inferred later from the values.

### 12.6 Many Receipts, One Root

Pair receipts and hash each pair, then pair the results, until a single digest remains: a Merkle root. To show that one receipt belongs to a set of n, it is enough to supply about log₂ n sibling digests along its path to the root. A million receipts need about 20.

### 12.7 Independent Witnesses

Give copies of a digest to several keepers who do not coordinate. If they later agree, a forger would have had to persuade or replace all of them. If any k of n must agree, the record survives the loss or corruption of up to n − k keepers. Independence is the property that matters, and it cannot be proved from inside the record.

### 12.8 Anchoring Outside

Publish a digest somewhere whose own record of time is hard to rewrite, and the content it fingerprints is fixed as existing no later than that moment. The anchor does not reveal the content, and it does not prove the content is correct, only that it has not changed since.

### 12.9 Replay Is Not Witness

Running a verifier again and getting the same answer shows that the computation is reproducible. It does not show that the computation measures what it claims to. A mathematical derivation, a machine regression, a replay and a human witness are four different checks. This book stamps them separately for that reason.

### 12.10 One-Way Admission

An append-only record admits new entries and never removes old ones. Admission is one-way: once a digest has been witnessed outside, the entry cannot be quietly withdrawn. What one-way admission cannot prevent is a false entry made at the start. Custody protects what was recorded; it cannot vouch for what was recorded.

### 12.11 The Record

The repository’s README states that the browser ledger uses SHA-256 within one session only, with no persistent storage, independent custody or external pinning yet (LIT: read for this manuscript). The repository holds chambers on custody, witnesses, seals, ancestry and irreversible admission (AMBER: present, not rerun). The one external replay in this book is GA-027, rerun in Chapter 13 and matching its committed receipt (LIT).

### 12.12 Toddler Corner

Write a secret number on a card, then tear it into a pattern only that card can match. Give a little piece to your grandma, a piece to your teacher and a piece to your friend. If someone later swaps your card for a fake, the pieces won’t fit. But if you wrote the wrong number on the card to begin with, the pieces fit just fine. The pieces show the card wasn’t changed. They can’t show the card was right.

### 12.13 Seed Poem · 3 / 6 / 9

*Records need witnesses.*

*A chain shows change, not truth.*

*Keepers who never confer make a forged story hard.*

### Note L · Upon Custody and Witness

A Merkle proof needs one sibling digest for each level of the tree, and the Engine finds the number of levels by halving until nothing is left to halve. Two cards, repeated: divide by two, add one to the count. For a million receipts and a little more, it stops after twenty passes. The Engine counts how many witnesses the proof needs; it cannot be one of them.

| Op | Nature | Acted upon | Receives | Statement of result |
| --- | --- | --- | --- | --- |
| 1 | ÷ | V₁, 2 | V₁ | half as many receipts at the next level up |
| 2 | + | V₂, 1 | V₂ | one more sibling digest in the proof |

Begin with V₁ = 2²⁰ = 1,048,576 receipts and V₂ = 0. Operations 1 and 2 form a cycle, repeated until V₁ = 1; V₂ then holds 20. Run (LIT).

## Chapter 13 · The Exceptional

In seven dimensions, one identity measures exactly how far any three directions fall short of forming a perfect plane, and the book ends there.

### 13.1 The Four Algebras

There are exactly four number systems in which lengths multiply and every nonzero element can be divided by: the reals, the complex numbers, the quaternions and the octonions, of dimensions 1, 2, 4 and 8. Each is built from the one before by doubling, and each doubling gives something up: order, then commutativity, then associativity. Nothing lies beyond the eighth dimension.

### 13.2 The Octonions

An octonion is a real number plus seven imaginary units, e₁ to e₇, each squaring to −1. The products of distinct units are read from the Interlude: for each signed line a b c, the first times the second is the third, with the line’s sign, and reversing the order reverses the sign. Every pair of units lies on exactly one line, so every product is determined.

### 13.3 Losing Associativity

In the octonions, (ab)c and a(bc) can differ. Their difference is the associator \[a, b, c\]. Some structure survives: any two octonions generate a copy of the quaternions, where the order of multiplication by brackets does not matter. Three generic directions do not. The associator is zero exactly when the three lie together in such a copy.

### 13.4 The Cross Product Returns

For imaginary octonions x and y, the imaginary part of xy defines a cross product in seven dimensions. As in §5.6, x × y is perpendicular to both, and its length squared is |x|²|y|² − (x · y)². Products of two vectors with these properties exist only in dimensions 3 and 7.

### 13.5 The Three-Form

Define φ(x, y, z) = (x × y) · z. It is alternating in its three arguments, like the triple product of Chapter 5. Written out in coordinates it has exactly seven terms, one for each signed line of the Interlude. The whole multiplication of the octonions is stored in this one object.

### 13.6 The Symmetry of φ

Rotations of seven-dimensional space form a family of dimension 21, one for each of its coordinate planes. Those that leave φ unchanged form the exceptional group G₂, of dimension 14. Infinitesimally, the conditions imposed by φ cut exactly 7 dimensions from 21: the verifier computes the rank of the action as 7 and its kernel as 14.

### 13.7 Calibration

For any three perpendicular unit vectors, the value of φ lies between −1 and +1. A 3-plane where φ reaches +1 is called associative. Such planes are special: a surface whose tangent planes are all associative has the least possible volume among its neighbours. The form φ is a ruler that awards a perfect score only to perfect planes.

### 13.8 The Identity

The shortfall from a perfect score is measured exactly by the associator:

```latex
4\,\lvert x \wedge y \wedge z \rvert^2 = 4\,\varphi(x,y,z)^2 + \lvert [x, y, z] \rvert^2
```

The left side is four times the squared volume of the box on x, y and z. For an orthonormal frame it is 4, so 1 − φ² = |\[x, y, z\]|²/4. A plane is associative, up to orientation, exactly when its associator vanishes.

### 13.9 The Seven Coordinate Planes

Of the 35 planes spanned by three coordinate axes, exactly seven have |φ| = 1: the seven lines of the Interlude. On four of them φ = +1; on 2 5 7, 3 4 7 and 3 5 6, φ = −1, the same plane with reversed orientation. On the other 28, φ = 0 and the associator has its full length 2.

### 13.10 The Space of Perfect Planes

The group G₂ moves associative planes to associative planes. At each of the seven coordinate planes the verifier finds an orbit of dimension 8 and a stabilizer of dimension 6, so 14 = 8 + 6. The directions that move along the orbit are exactly the directions in which the associator stays zero to first order: the orbit fills the space of nearby associative planes.

### 13.11 The Record

The associative Grassmannian is study GA-027. Its verifier was rerun from a fresh clone of the repository for this manuscript, with SymPy 1.14, and produced output identical to the committed receipt: 2,984 checks, 0 failed (LIT). It proves the identity of §13.8 as a polynomial in 21 unknowns and catches a single flipped sign. Two cautions. About ten of the 2,984 checks carry the result; the 2,916 rational-frame checks are already implied by the identity. And §13.10 is checked at the seven coordinate planes only; extending it to every associative plane assumes G₂ acts transitively, which the verifier does not check (AMBER). The earlier exceptional studies, GA-018 to GA-026, were not rerun (AMBER).

### 13.12 Toddler Corner

In a world with seven directions, take any three sticks that poke out at right angles. A magic ruler gives them a score. A perfect score means the three sticks make one of the special, perfect corners. Anything less, and a second ruler tells you exactly how much less. The two scores always fit together perfectly, like the two halves of a broken cookie. That’s where this book ends.

### 13.13 Seed Poem · 3 / 6 / 9

*Seven directions agree.*

*Each triangle knows its distance home.*

*The associator measures exactly what the calibration leaves unfinished.*

### Note M · Upon the Exceptional

The last table is the shortest in arithmetic and the longest in meaning. From the single number seven the Engine counts the rotations of seven-dimensional space, removes the seven conditions that the form φ imposes, and removes the six that fix a single associative plane, leaving the eight dimensions in which such planes can move. It counts the group and cannot see it. The original notes put the limit plainly: the Engine “can do whatever we know how to order it to perform.” The ordering is ours; so is the understanding.

| Op | Nature | Acted upon | Receives | Statement of result |
| --- | --- | --- | --- | --- |
| 1 | − | V₁, 1 | V₂ | 6 |
| 2 | × | V₁, V₂ | V₃ | 42 |
| 3 | ÷ | V₃, 2 | V₄ | 21, the rotations of seven dimensions |
| 4 | − | V₄, V₁ | V₅ | 14, the group G₂ |
| 5 | − | V₅, 6 | V₆ | 8, the associative Grassmannian |

The input column holds V₁ = 7. Run (LIT); the counts agree with the ranks GA-027 computes, rerun in §13.11 (LIT).

## Receipts

One study in this book was rerun from the repository and matched its committed receipt; every other machine check is cited as the repository states it.

| Chapter | Study in the repository | Proved in the text | Machine check | Stamp |
| --- | --- | --- | --- | --- |
| 1 The Fulcrum | GA-001 | §1.5, §1.6 | 128-bit negation | AMBER |
| 2 The Shadow | GA-002 | §2.3, §2.6; values in §2.9 exact | bound at index 93, shared byte layout | AMBER |
| 3 The Golden Ratio | GA-003 | §3.3 to §3.9 | 92 Cassini indices, 92 transitions | AMBER |
| 4 The Square | GA-004 | §4.3 to §4.7 | 6,561-quadruple grid | AMBER |
| 5 The Cube | GA-005 | §5.3, §5.4, §5.8 | 19,683-triple regression | AMBER |
| 6 The Tesseract | GA-006 | §6.3, §6.4, §6.7 | 34,560 configurations | AMBER |
| 7 The Toroid | GA-007 | §7.4, §7.6, §7.7, §7.9 | seams, surface equation, quadrature | AMBER |
| Interlude | GA-026 signs | the seven exclusive-or lines | GA-027 sign-flip test | LIT |
| 8 The Hopf Link | Hopf chambers | §8.2, §8.3 | not rerun | AMBER |
| 9 Quaternions and Spinors | quaternion, spinor, Clifford chambers | §9.2 to §9.7 | not rerun | AMBER |
| 10 The Noble Spectra | noble series | relations stated; values from standard tables | not rerun | AMBER |
| 11 Foam | foam chambers | §11.4, §11.9 | not rerun | AMBER |
| 12 Custody and Witness | custody and witness chambers | the README’s own limits, read | not rerun | LIT (README) |
| 13 The Exceptional | GA-027 | §13.8, §13.9 | 2,984 checks, 0 failed, identical receipt | LIT |

No claim in this book is stamped DEAD. Three statements were corrected while it was written: the vector set of the cube’s regression (§5.10), the extent of GA-027’s sign-flip test (Interlude) and the sign convention for planes as quaternions (§9.9).

The thirteen Notes, A to M, were each run as programs on an engine simulator written for this manuscript, which executes numbered operations on variable columns in the form of Note G: 1,732 cases in all, every stated result reached (LIT). As known-bad checks, the tables of Notes D, E and H were each run again with one operation’s sign flipped, and each then failed as it should (LIT).

Two Notes were added after the thirteen: Note N, upon the seven lines of the Interlude, and Note G, continued, the torus mesh built as a cycle. With them the engine program runs 1,737 cases, every stated result reached, and five known-bad variants, each detected (LIT). The program and its receipt are in the repository at notes/engine.py and notes/engine-receipt.json; two runs give byte-identical receipts.

## What This Book Does Not Claim

- That any physical system has the geometry described here. Foam, spectra and tori are used as pictures; physical claims need physical evidence.
- That a browser ledger is durable or independently held. The repository states that it is neither, yet.
- That a regression proves a theorem. Finite checks support the algebra in the text; they do not replace it.
- That every associative plane behaves as the seven coordinate planes do. That extension rests on an assumption the verifier does not test.

.dlw
