# GA-070 — The Temporal Foam Architecture

A 48 by 36 periodic torus inherits the state of each preceding tick. For k=0..359, append a phase phi_k=2 pi k/360+seedPhase and fixed amplitude A in [0,0.005]. Apply F_k=V_A U_A to every current vertex. Replay inverses in reverse chronological order. The analytic composition is reversible; finite precision is not exact. Measure circular angular error against the initial reference and retain the maximum over all vertices. A deliberately ascending inverse schedule is a negative control, not a valid repair.

The mesh has 1728 vertices, 5184 edges and 3456 triangular faces. Connectivity and coordinate area are preserved by the underlying smooth shears; embedded surface area and straight-chord geometry need not be preserved. No actual quantum gravity is modeled. Browser history is session-local, capped at 360 transformations; export includes the complete schedule, state and replay diagnostics. Replay does not mutate the original forward history.

## Seed poem · 3 / 6 / 9

Time inherits geometry.

Every fluctuation remembers its preceding state.

Reverse chronology restores reference without rewriting the recorded past.

.dlw
