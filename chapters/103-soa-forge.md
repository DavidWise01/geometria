# GA-103 — SOA 2.3: The Forge of Anton

Generate twelve standalone Rust programs from a frozen source template with a validated count-field width of 1–12. The native integration test compiles each program using rustc in a temporary directory, executes its three fixed synthetic populations, and compares logical payload sizes against GA101. Each generated program reconstructs its own run tuples and asserts equality with the complete source population. The reference uses actual logical bit vectors, while the candidate uses run tuples and reports their logical bit length; binary encoding parity is not tested. Temporary-directory isolation is not an operating-system sandbox. No untrusted source input, arbitrary commands, repository edits or automatic deployment of candidates. The browser is a proposal preview, not a compiler or remote execution interface. Native tests must pass before claiming actual compilation evidence.

## Seed poem

Fire refines methods.

Every candidate confronts its frozen reference.

The forge creates improvements while conserving every inherited observation.

.dlw
