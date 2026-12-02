# GA-057 — The Noble Gas Voigt Architecture

The thermal Gaussian and homogeneous Lorentzian unite by convolution. In dimensionless standard-normal coordinates, V(x;sigma,gamma) = integral phi(z) gamma/[pi ((x-sigma*z)^2+gamma^2)] dz. Sigma is the Gaussian standard deviation and gamma is Lorentzian half width at half maximum. Both kernels have unit area. The chamber uses midpoint quadrature over z in [-9,9], with 2048 intervals, and restricts gamma/sigma to [0.25,4]. This is an approximation, not an exact Voigt evaluator; tails and discretization error remain. The five noble-gas Doppler widths use inherited approximate wavelengths and isotope masses. Homogeneous broadening is hypothetical, not measured pressure or lifetime data. Session observations remain local and bounded at 1024.

## Seed poem · 3 / 6 / 9

Distributions embrace continuity.

Thermal motion meets finite spectral lifetimes.

Complementary spectral mechanisms preserve identity through one shared distribution.

.dlw
