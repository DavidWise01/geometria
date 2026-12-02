# GA-061 — The Noble Gas Information Architecture

For 256 discrete probability bins, Shannon entropy H(P)=-sum p log2 p lies between 0 and 8 bits, with 0 log2 0 defined as zero. Jensen-Shannon divergence J(P,Q)=H((P+Q)/2)-(H(P)+H(Q))/2 lies between 0 and 1 bit. Total variation is half the L1 distance. Negative reconstruction bins are not probabilities: reject entropy evaluation, retain signed diagnostics, and do not clip or silently normalize.

The chamber uses inherited approximate wavelengths and isotope masses for five noble gases. A synthetic Gaussian on a fixed frequency grid is compared with its circular convolution with a normalized three-point kernel [a/2,1-a,a/2]. This is a controlled smoothing experiment, not an actual finite-window interferometer reconstruction. Concavity and permutation invariance imply entropy cannot decrease under this smoothing; this does not imply a general law for reconstruction errors or physical thermodynamic entropy. The chamber reports entropy, Jensen-Shannon divergence, total variation and negative mass for a separate signed adversarial probe. Session records are bounded at 1024; external custody is absent.

## Seed poem · 3 / 6 / 9

Uncertainty preserves possibility.

Finite observations constrain their spectral inheritance.

Every valid distribution retains normalization without inventing missing evidence.

.dlw
