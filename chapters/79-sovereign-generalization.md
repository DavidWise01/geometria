# GA-079 — The Sovereign Generalization Architecture

Retain the GA-078 population, nine snapshots and future observation. Partition the initial 48x36 patch by major coordinate index: columns 0..23 train, 24..35 validation, 36..47 test. Identity and initial regions are disjoint, but nearby boundary points and deterministic dynamics are dependent. Fit only on training labels. Select memory depth 1..9 and resolution 12x9,24x18,48x36 by validation log loss; ties favor earlier candidates. Evaluate the selected model on test only. Use GA-078 smoothing (n_mz+1/1728)/(n_m+1). Compare against a training-only marginal baseline. Freeze the selected model and evaluate corresponding test-region particles at seed 370 and amplitude .005, and seed 369 and amplitude .01. Shift probes are diagnostics, not independent random samples. All populations are simulated. Repeated interactive use can turn test data into development data. Export selected parameters and diagnostics. No physical prediction or external custody.

## Seed poem · 3 / 6 / 9

Understanding crosses boundaries.

Unfamiliar witnesses challenge retained geometric knowledge.

Every sovereign prediction confronts uncertainty beyond its original territory.

.dlw
