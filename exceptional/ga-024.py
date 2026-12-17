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
