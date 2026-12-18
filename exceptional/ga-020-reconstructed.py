# GA-020 · Nijenhuis obstruction · RECONSTRUCTED 2026-12-18 from the claim on
# exceptional/ga-020.html ("315 assertions passed; 21 zero and 84 nonzero tensor
# values, each nonzero value having squared norm 16"). The original verifier is
# not in the repository; this is a rebuild, not a recovery.
#
# Setting: S^6 in Im(O) = R^7, almost complex structure J_p(X) = p x X, with the
# octonion cross product from the seven signed Fano lines used in GA-026.
# On the round sphere the Levi-Civita derivative of J is (nabla_X J)Y = (X x Y)^T,
# the tangent part at p. The Nijenhuis tensor of a torsion-free connection is
#   N(X,Y) = (nabla_JX J)Y - (nabla_JY J)X - J(nabla_X J)Y + J(nabla_Y J)X.
# Points p = e_1..e_7; tangent basis at p = the other six e_j; 15 pairs each.
# All arithmetic is in integers.
LINES=[(1,2,3,1),(1,4,5,1),(1,6,7,1),(2,4,6,1),(2,5,7,-1),(3,4,7,-1),(3,5,6,-1)]
T={}
for a,b,c,s in LINES:
    for (i,j,k) in ((a,b,c),(b,c,a),(c,a,b)):
        T[(i,j)]=(k,s); T[(j,i)]=(k,-s)
def e(i): v=[0]*8; v[i]=1; return v
def cross(u,v):
    w=[0]*8
    for i in range(1,8):
        if u[i]:
            for j in range(1,8):
                if v[j] and i!=j:
                    k,s=T[(i,j)]; w[k]+=s*u[i]*v[j]
    return w
def dot(u,v): return sum(a*b for a,b in zip(u,v))
def add(*vs): return [sum(x) for x in zip(*vs)]
def neg(u): return [-a for a in u]
def scale(c,u): return [c*a for a in u]
n=0
def check(x):
    global n
    if not x: raise AssertionError(n)
    n+=1
# the cross product is a genuine 7-d cross product (alternative, orthogonal, unit)
for i in range(1,8):
    for j in range(1,8):
        if i!=j:
            w=cross(e(i),e(j)); check(dot(w,w)==1); check(dot(w,e(i))==0)
            check(cross(e(i),cross(e(i),e(j)))==neg(e(j)))
zero=nonzero=0; norms=set()
for p in range(1,8):
    P=e(p)
    J=lambda X: cross(P,X)
    tan=lambda X: add(X,scale(-dot(X,P),P))
    D=lambda X,Y: tan(cross(X,Y))                  # (nabla_X J) Y
    basis=[e(j) for j in range(1,8) if j!=p]
    for X in basis: check(J(J(X))==neg(X))         # J^2 = -1 on T_pS^6
    for a in range(6):
        for b in range(a+1,6):
            X,Y=basis[a],basis[b]
            N=add(D(J(X),Y),neg(D(J(Y),X)),neg(J(D(X,Y))),J(D(Y,X)))
            Nyx=add(D(J(Y),X),neg(D(J(X),Y)),neg(J(D(Y,X))),J(D(X,Y)))
            check(dot(N,P)==0)                     # tangent
            check(Nyx==neg(N))                     # antisymmetric
            q=dot(N,N); norms.add(q)
            check((q==0)==(J(X)==Y or J(X)==neg(Y)))   # zero exactly on complex lines
            if q==0: zero+=1
            else: nonzero+=1
check(zero==21); check(nonzero==84); check(norms=={0,16})
print({'assertions':n,'points':7,'pairs':zero+nonzero,'zero':zero,'nonzero':nonzero,'squared_norms':sorted(norms)})
