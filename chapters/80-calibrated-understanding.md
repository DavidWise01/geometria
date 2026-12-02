# GA-080 — The Architecture of Calibrated Understanding

Reuse GA-079 training, validation and test partitions. Choose the model by validation log loss. Use ten equal-width confidence bins for top-label ECE. Ties in predicted label favor smallest label. On validation only, scan thresholds 0..1 in increments .05; choose greatest coverage with at least 25% coverage and 80% selective accuracy, ties favor lower threshold. Unseen states always abstain. If no threshold qualifies, abstain on everything. Freeze threshold and model before original and shifted test evaluation. Report ECE on all predictions and selective accuracy only on accepted predictions; zero acceptance is undefined, not perfect accuracy. These empirical diagnostics do not guarantee calibration or future performance. Repeated use of prior test populations is developmental, not fresh independent validation.

## Seed poem

Wisdom recognizes uncertainty.

Evidence constrains confidence before predictive admission.

Every sovereign witness preserves uncertainty when evidence remains insufficient.

.dlw
