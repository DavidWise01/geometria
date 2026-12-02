# GA-075 — The Diodic Information Channel

Use GA-074's 1728 particles, initial fine labels and seeded shear schedule. For observed source cells i and observed destination cells j, count n_ij, define C_ij=n_ij/n_i and empirical prior p_i=n_i/N. Empty source cells are excluded, not assigned invented distributions. The posterior is n_ij/n_j, distinct from an inverse geometric map. The empirical mutual information is sum p_i C_ij log2(C_ij/q_j), q_j=sum p_i C_ij.

For a fixed empirical channel, estimate capacity using Blahut-Arimoto iterations from a uniform positive input prior. At each iteration compute D_i=D(C_i||q), lower bound sum p_i D_i and upper bound max D_i. Update p_i proportional to p_i 2^D_i. Retain the last bound pair, iteration count and gap; no exact convergence claim. These bounds are mathematical for the estimated finite channel in exact arithmetic; floating-point residuals are not formal certificates. Capacity optimizes over observed source cells only and is not a physical channel capacity or a population estimate. No independent custody. Stress amplitudes above .005 are diagnostic.

## Seed poem · 3 / 6 / 9

Channels preserve direction.

Conditional witnesses retain their observed ancestry.

Information traverses geometry without inventing unobserved origins or histories.

.dlw
