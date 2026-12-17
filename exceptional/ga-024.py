from itertools import product
def zero(): return [[0]*3 for _ in range(3)]
gens=[]
for i in range(3):
 for j in range(i+1,3):
  A=zero(); A[i][j]=1; A[j][i]=-1; gens.append((A,zero()))
  B=zero(); B[i][j]=B[j][i]=1; gens.append((zero(),B))
for i in range(2):
 B=zero(); B[i][i]=1; B[2][2]=-1; gens.append((zero(),B))
def eps(i,j,k):
 return 0 if len({i,j,k})<3 else (1 if (i-j)*(j-k)*(k-i)>0 else -1)
n=0
for G in gens:
 for A in G:
  for i,j,k in product(range(3),repeat=3):
   assert sum(A[l][i]*eps(l,j,k)+A[l][j]*eps(i,l,k)+A[l][k]*eps(i,j,l) for l in range(3))==0
   n+=1
print(n)
# v0+1, 2026-12-17, appended: delta-invariance separates the two filings.
# X acting on the metric delta gives (X.delta)_ij = X_ji + X_ij.
# It vanishes exactly when X is antisymmetric, so every A-slot generator must
# give zero and every nonzero B-slot generator must not.
m=0
def on_delta(X):
 return [[X[j][i]+X[i][j] for j in range(3)] for i in range(3)]
for A,B in gens:
 if any(map(any,A)):
  assert on_delta(A)==zero(); m+=1
 if any(map(any,B)):
  assert on_delta(B)!=zero(); m+=1
print({'delta_checks':m,'antisymmetric':sum(1 for A,_ in gens if any(map(any,A))),'symmetric':sum(1 for _,B in gens if any(map(any,B)))})
