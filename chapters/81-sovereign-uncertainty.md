# GA-081 — The Architecture of Sovereign Uncertainty

Retain GA-079 particle dynamics. Training indices 0..864; model selection 864..1080; calibration 1080..1296; test 1296..1728 (half-open). Fit 27 memory models on training only; select by validation log loss, then freeze. Nonconformity is 1 minus the smoothed predicted probability of the true label. For calibration size n=216 use rank ceil((n+1)(1-alpha)); if rank exceeds n use infinity. Include all labels with score <= quantile, including ties. Evaluate alpha .05,.10,.20 on original and two shifted test conditions, reporting coverage, mean cardinality, empty sets and full sets. No independent exchangeability established: spatial dependence, prior development use and shifts preclude claiming a distribution-free coverage guarantee here. Native tests qualify the rank and set primitives, not browser parity. Simulation only.

## Seed poem · 3 / 6 / 9

Uncertainty preserves possibility.

Bounded witnesses admit multiple geometric futures.

Every sovereign prediction retains ambiguity until evidence resolves alternatives.

.dlw
