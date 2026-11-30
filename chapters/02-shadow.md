# Chapter Two — The Shadow of One

F(0)=0, F(1)=1, F(n+2)=F(n+1)+F(n). The repeated value 1 does not merge its two indices. Each receipt records the index of the observation, the Fibonacci index, the value and the previous digest.

For n>=2 the recurrence determines the next value from the two predecessors. Induction proves that these initial conditions determine a unique sequence: the first two values are fixed; if the first k values agree, the next sum agrees as well.

The laboratory constructs adjacent squares of side lengths F(1), F(2), ... . Starting with a unit square, a second unit square adjoins its right edge. The next square of side two adjoins the resulting rectangle's top edge. Successive squares attach to the left, bottom, right and top in rotation. The rectangle's side lengths after k squares are F(k), F(k+1), up to orientation. Adding the next square creates the next rectangle by the recurrence. The circular arcs are quarter-circle approximations, not a true logarithmic spiral. The display can rotate and recolor these same coordinates without changing the recorded integer sequence.

The Rust kernel accepts indices 0 through 93, since F(93) fits in u64 and F(94) does not. Browser arithmetic uses BigInt. The browser ledger commits the same byte encoding as Rust: ASCII GA002 followed by the literal backslash and zero, then three unsigned big-endian 64-bit fields (receipt index, Fibonacci index, value) and 32 bytes of previous digest. The genesis previous digest is all zero bytes. Capacity is 1024 receipts. Repeated observations are allowed as distinct receipts.

A hash chain can reveal inconsistent alterations, but cannot establish independent custody or prevent an attacker from rebuilding an entire chain. The browser prototype is session-local and is not a durable archive. Mathematical derivation, implementation tests, and replay are different checks, not independent human witnesses.

## Seed poem · 3 / 6 / 9

*Equality preserves difference.*

*Each recurrence inherits two distinct witnesses.*

*One enduring record preserves emergence without collapsing ancestral identities.*

.dlw
