# GA-060 — The Noble Gas Spectral Reconstruction Architecture

For frequency offset f in Hz, C(t)=integral S(f) exp(2 pi i f t) df. A finite set of complex coherence samples can reconstruct the discrete spectral bins, not arbitrary continuous spectra. Use N=256, sample interval dt, period N dt, bin spacing 1/(N dt), and signed bins -N/2 through N/2-1. Model a normalized spectrum by nonnegative discrete weights summing to one. Its characteristic samples use the positive exponent; inverse reconstruction uses the negative exponent and division by N. The centered index convention is consistent at both boundaries.

For the five noble gas domains the inherited approximate Doppler sigma gives the frequency scale. Sample Gaussian, Lorentzian, or pseudo-Voigt mixtures on the discrete grid; the latter is explicitly not the exact Voigt convolution. A periodic Hann window centered at zero delay trades frequency resolution for lower sidelobes; its zero-delay value is one, preserving the sum of reconstructed bins. A rectangular window recovers the original discrete weights to floating point precision when every sample is available. Truncating to a symmetric delay subset alters the reconstructed spectrum, and may generate negative estimates. Do not clip them. Frequencies separated by integer multiples of the sampling frequency produce identical samples; this is nonidentifiability, not automatic alias detection.

The chamber exposes available delay samples, window selection, frequency spacing and maximum reconstruction error. It uses synthetic baseband spectra, not sampled optical carriers or measured interferograms. A session ledger holds at most 1024 model observations; external custody is not established.

## Seed poem · 3 / 6 / 9

Memory reconstructs light.

Finite observations retain bounded spectral resolution.

Complementary transformations recover structure without inventing missing temporal evidence.

.dlw
