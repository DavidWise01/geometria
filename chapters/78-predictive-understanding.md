# GA-078 — The Architecture of Predictive Understanding

Use GA-077's 1728 particles, nine observations ending at tick 270, and future fine-grid labels at tick 360. Split by particle index modulo four: residue zero is evaluation (432), other residues training (1296). This interleaved spatial holdout is disjoint by identity, not independent by trajectory or spatial region. For each nested memory depth, estimate a categorical predictive law with training-only counts: P(z|m)=(n_mz+1/1728)/(n_m+1). Unseen memory states yield the uniform distribution. All 1728 possible output labels are included. Compare held-out log loss to a training-only marginal baseline with the same smoothing. Record unseen-state fraction, training loss and held-out loss; no monotonic improvement is assumed. Evaluation is diagnostic, not a basis for claiming independently validated hyperparameter selection. Seed 369 default; amplitude .005 default; stress above .005 unqualified. No physical predictions or external custody.

## Seed poem · 3 / 6 / 9

Understanding confronts uncertainty.

Unseen witnesses qualify retained geometric memory.

Every prediction encounters evidence beyond its remembered historical boundaries.

.dlw
