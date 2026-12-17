# Notes A to N — The Engine

Each chapter of the manuscript closes with a lettered Note in the form of Ada Lovelace's Note G: numbered operations, the variable columns V1, V2, … they act on, the column that receives each result, and a statement of what it holds. `engine.py` defines every one of those tables, runs it on its cases and asserts its stated result.

Run `python engine.py` with Python 3.8 or later. It needs no packages, no network and no input. It prints a JSON receipt; two runs produce byte-identical output, and that output is committed as `engine-receipt.json`.

The receipt's fields:

- `notes`: one entry per Note. `operations` counts the rows of its table; `cases` counts the inputs it was run on; `cycle` marks a table whose operations repeat; `G_continued` adds the counts of the 48 × 36 torus mesh; `N` lists the seven lines and the 21 pairs they cover.
- `cases_total`: every case run across all Notes, 1,737.
- `known_bad_detected`: five deliberately broken tables, one operation changed or one line replaced; each must be `true`, meaning the break was caught.
- `failed`: always 0. Any failed statement stops the program with an assertion error before a receipt is printed.

The Engine's own operations are addition, subtraction, multiplication and division. Note N also uses bitwise exclusive-or, which the original Engine did not have.

A matching receipt shows that the tables still compute what the manuscript states. It does not prove the theorems behind them; the manuscript's derivations do that. The workflow `notes-engine.yml` reruns the program on every push and fails if the receipt changes.

## Seed poem · 3 / 6 / 9

*Operations preserve meaning.*

*Every card records its column's history.*

*The Engine orders symbols; understanding remains ours to supply.*

.dlw
