# GA-063 — The Noble Gas Fisher Architecture

Use 256 discrete frequency bins x_i=(i-128)/16 GHz. Define normalized Gaussian weights proportional to exp(-(x_i-mu)^2/(2 sigma^2)), with coordinates mu and eta=ln(sigma). The score vectors are centered versions of A=(x-mu)/sigma^2 and B=(x-mu)^2/sigma^2. The Fisher matrix is their covariance under P. Centering accounts for the discrete normalization derivative. It is symmetric and positive semidefinite. The continuous untruncated Gaussian limit gives g_mu_mu=1/sigma^2, g_eta_eta=2 and zero cross term, but finite grids need not equal that limit.

For small parameter increments, KL divergence in bits is approximated by dtheta^T g dtheta/(2 ln 2). The chamber compares this approximation to direct discrete KL. It uses inherited approximate noble-gas wavelengths and mass numbers for a thermal width scale, not measured spectra. The metric is statistical distinguishability, not a physical spacetime metric. Parameter values are bounded and all probabilities must remain strictly positive; underflow is rejected, not silently repaired. Session observations are capped at 1024 and are not independent custody.

## Seed poem · 3 / 6 / 9

Difference becomes geometry.

Local sensitivity reveals hidden spectral relationships.

Complementary directions share curvature without surrendering their distinct ancestry.

.dlw
