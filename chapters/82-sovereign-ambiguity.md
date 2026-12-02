# GA-082 — The Architecture of Sovereign Ambiguity

Reuse GA-081's training, selection, calibration and test partitions and 27 candidate models. Compare ordinary nonconformity 1-p(z) with deterministic cumulative-mass nonconformity: sort labels by descending probability, breaking ties by ascending label, and score each label by the cumulative sum including that label (clamp at one for rounding). Calibrate each method separately using the same finite-sample corrected rank and include scores at or below its threshold. This deterministic cumulative-score variant is not randomized APS. Equal-probability labels may be split by label order, so label permutation sensitivity remains a limitation. Compare marginal empirical coverage, mean size, empty and full sets at three nominal levels on original and two shifted conditions. No exchangeability established and no efficiency superiority assumed. Simulation only.

## Seed poem

Ambiguity preserves alternatives.

Probability distributes possibility across geometric futures.

Every bounded witness retains alternatives until evidence resolves uncertainty.

.dlw
