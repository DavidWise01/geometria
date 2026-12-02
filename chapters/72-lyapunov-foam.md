# GA-072 — The Lyapunov Foam Architecture

For each reference vertex, accumulate the analytical derivative along the GA-070 trajectory. With b=3A cos(3v+phi), c=6A cos(6u'-phi), the one-step derivative is [[1,b],[c,1+bc]]. Left-multiply the accumulated tensor. Its exact determinant is one. For a real 2x2 matrix [[a,b],[c,d]], define h=hypot(a+d,c-b), k=hypot(a-d,c+b). Its largest singular value is (h+k)/2; estimate the smaller via abs(det J)/sigmaMax, reporting determinant cancellation rather than silently enforcing unity. The finite-time maximal stretching rate is ln(sigmaMax)/N. Zero time is undefined. These rates concern the flat angular coordinate metric, not the embedded physical torus; a finite-time positive rate is not proof of chaos. Seed 369, amplitude 0.005, 360 ticks, 48 by 36 vertices. The stress range through 0.03 is diagnostic only. Export all tensors and numerical residuals. No physical quantum gravity or external custody is claimed.

## Seed poem · 3 / 6 / 9

Stretching preserves complementarity.

Every deformation carries its contracting witness.

Two directions inherit geometry while preserving one coordinate constant.

.dlw
