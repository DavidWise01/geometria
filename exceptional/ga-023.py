import sympy as s
from itertools import combinations
I=s.I
E=s.eye(3); V=[E[:,i] for i in range(3)]+[I*E[:,i] for i in range(3)]
M=[]; n=0
for x,y in combinations(V,2):
 A=x*y.conjugate().T+y*x.conjugate().T; A=A-s.trace(A)*s.eye(3)/3
 assert A+A.conjugate().T==s.zeros(3); n+=1
 assert s.trace(A)==0; n+=1
 M.append(s.Matrix([s.re(z) for z in A]+[s.im(z) for z in A]))
r=s.Matrix.hstack(*M).rank(); assert r==8; n+=1
print({'assertions':n,'pairs':len(M),'span_rank':r})
