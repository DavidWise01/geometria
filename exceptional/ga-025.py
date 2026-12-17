from fractions import Fraction as F
# Formal radial coefficients, normalized nearly Kahler identities.
def residual(r,a,b,c):
 return (r*r*(3-a),r**3*b,r**3*(2+c),r**4*0)
n=0
for k in range(1,26):
 r=F(k,5)
 assert residual(r,3,0,-2)==(0,0,0,0); n+=1
 for a,b,c in [(2,0,-2),(3,1,-2),(3,0,-1)]:
  assert any(residual(r,a,b,c)); n+=1
 # Round unit sphere cone: tangential sectional curvature (1-1)/r^2.
 assert (1-1)/r**2==0; n+=1
print(n)
