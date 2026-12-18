# GEOMETRIA × AKASHA

The Geometry of Existence — powered by the Akashic Engine.

GA-001: additive fulcrum. GA-002: Fibonacci indexed ancestry.
Seven chapter drafts: GA-003 golden ratio, GA-004 oriented area, GA-005 oriented volume, GA-006 tesseract, GA-007 ring torus; generative Canvas2D laboratory, native Rust kernel.
[Laboratory](https://davidwise01.github.io/geometria/)
[Chapter 1](chapters/01-fulcrum.md) · [Chapter 2](chapters/02-shadow.md) · [Chapter 3](chapters/03-golden-ratio.md) · [Chapter 4](chapters/04-square.md) · [Chapter 5](chapters/05-cube.md) · [Chapter 6](chapters/06-tesseract.md) · [Chapter 7](chapters/07-toroid.md)

Run cargo test. Serve index.html and lab.js on HTTPS or localhost.
Browser ledger uses SHA-256; local session only. No WASM execution, persistent storage, independent custody, or external pinning yet.
Pages deployment requires repository Pages activation and successful workflow.
Manuscript: [Geometria, 13 chapters of 13 sections with one Interlude](chapters/geometria-manuscript.md). Its operation tables run in the [notes engine](notes/README.md), rechecked on every push.

Known-bad: branch `known-bad/note-d` changes one sign in Note D (op 3, `-` to `+`) and exists to stay red. [Pull request #1](https://github.com/DavidWise01/geometria/pull/1) shows the check failing on it in public. Never merge it. GA-027 is rechecked on every push the same way, against `exceptional/ga-027-results.json`; GA-023, GA-024 and GA-025 (Python) and GA-026 (Node 22) each have their own check against a baseline first recorded on 2026-12-17 or 2026-12-18. GA-020 has a reconstructed verifier (`exceptional/ga-020-reconstructed.py`, rebuilt 2026-12-18 from the claim on its page; it reproduces 21 zero and 84 nonzero values of squared norm 16, but runs 486 checks where the page says 315). GA-018, GA-019, GA-021 and GA-022 still have no verifier in the repository. A weekly job reruns the engine on `known-bad/note-d` and turns red if that branch ever passes. All five checks (`receipt`, `ga-023`, `ga-024`, `ga-025`, `ga-027`) are required before anything merges into `main`.

How changes land: every change arrives as a pull request; it merges only when all five checks are green; nobody can bypass that, the owner included. A deliberately red pull request was refused on 2026-12-18 to prove it.
.dlw
