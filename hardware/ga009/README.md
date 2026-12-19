# GA-009 R2 · Hilbert Hotel in Jacobi space

[Open the clocked chamber](https://davidwise01.github.io/geometria/ga-009-hardware.html) · [Floating point chamber](https://davidwise01.github.io/geometria/ga-009.html)

The SystemVerilog module `hotel` accepts one observation at a time. Two independent fixed-point units iterate the quadratic map. A third unit reads the ideal normalized Josephson current from a ROM. All three feed one reversible real-valued Jacobi transform approximated by fixed coefficients. This is a digital simulation. The design has no measured clock rate or physical junction.

## Reproduce the test

From the repository root, run `sh hardware/ga009/run.sh` with Verilator 5, a C++ compiler, Make and Node.js installed. The test generates local working files and refreshes the result and waveform in this directory. The original run used Verilator 5.054 and Node.js 24.24.0.

- `hotel.sv` and `sine.hex` contain the RTL and 360 signed 18-bit ROM words. Run tools in this directory for the relative ROM path.
- `bench.cpp` drives the clock, changes the input bus immediately after capture, issues another start on edge 40 and tests reset at each precommit boundary. A time step in the waveform is arbitrary.
- `verify.cjs` builds 1,024 deterministic stimuli, compares the captured RTL registers with the browser model on every active edge, and verifies each RAM word. The initial comparison set includes both an escape exactly at step 96 and a nonescaping state.
- `boot.vcd` is the Verilator waveform for reset, the first transaction and the next start. Open it in a VCD viewer. Browser exports contain the selected JavaScript model trace and use an illustrative time scale.
- `results.json` separates bit agreement from differences against the original floating point chamber. The web page runs the JavaScript cycle model. The HDL test runs separately.

## Rising-edge protocol

| Edge | Operation |
| --- | --- |
| 1 | With idle, valid inputs and available capacity, start captures the bus. A starts at zero and B at the seed. |
| 2 | C latches the sine word. A and B test step 0 and advance if still active. |
| 3–98 | Test steps 1–96. Hold each escaped lane independently. The final test never advances the orbit. |
| 99 | Normalize A and B. Combinational Jacobi outputs settle from the pin registers. |
| 100 | Store one record, increment count, drop busy and assert done for one clock. |

Start while busy, full or outside the domain pulses refused. It leaves any active transaction running. The synchronous reset takes priority and invalidates every room without scrubbing RAM. Read requests return the pre-edge population after the edge. A simultaneous write cannot change the meaning of the requested room. Invalid reads return zero with read_valid low. Room 0 is newest. Physical address is count − 1 − room for valid reads. The 1,024 × 384-bit logical RAM holds 48 KiB. A full register rejects new starts until reset.

## Numbers and record format

- The input c has magnitude at most two. Seed components lie in [−2, 2]. The signed 32-bit Q4.28 bus includes the sign in the integer width. Products retain 64 bits. Arithmetic right shifts round toward negative infinity after the product difference or doubled cross product. Escape uses a strict squared radius greater than four.
- The two 7-bit counters distinguish steps 0 through 96. Escape flags distinguish an escape on step 96 from a cutoff. The output pins are signed 18-bit Q2.16. X and Y are step counts divided by 96 rounded to nearest. For n in 1…8, phase in degrees is (F(n+1) − F(n)) × t + δ modulo 360. The ROM stores round(65536 × sin(phase)) in two's complement. The angle t is 0…360, and δ is −180…180.
- With A = (x,0,0), B = (0,y,0) and C = (0,0,z), the basis packs ρ = (B − A)/√2, λ = (2C − A − B)/√6 and G = (A + B + C)/√3. Products use rounded Q2.16 coefficients and arithmetic truncation.
- A record from MSB to LSB contains a zero pad bit, four input words (a,b,u,v), n (4), t (9), δ (10), two escape flags, both step counters, x, y, z and nine basis coordinates. Components within each vector are ordered x, y, z.

## Precision boundary

At c = 0 the Julia seed 1.000000001 rounds to 1 in Q4.28. The original floating point calculation escapes at step 30. The quantized orbit remains fixed through the cutoff. The two numerical models can diverge near boundaries even when RTL and cycle model agree bit for bit.
