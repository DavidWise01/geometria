"""GEOMETRIA × AKASHA / GA-027. Run python ga-027.py with SymPy 1.14.
The output is a deterministic JSON receipt. No network or external input.
Reference: Harvey & Lawson, Calibrated geometries (1982), IV.1, Thm 1.6.
"""
from collections import Counter
from itertools import combinations
import json
import sympy as s

# One-based signed triples from exceptional/ga-026.js, blob d2cf5877.
terms = [(1,2,3,1),(1,4,5,1),(1,6,7,1),(2,4,6,1),
         (2,5,7,-1),(3,4,7,-1),(3,5,6,-1)]
axes = range(7)
E = [tuple(int(i == j) for i in axes) for j in axes]
checks = Counter()

def check(label, ok):
    if not ok:
        raise ArithmeticError((label, checks[label]))
    checks[label] += 1

def dot(x,y):
    return sum(a*b for a,b in zip(x,y))

def cross(x,y):
    out = [0]*7
    for a,b,c,h in terms:
        for i,j,k in [(a,b,c),(b,c,a),(c,a,b)]:
            out[k-1] += h*(x[i-1]*y[j-1]-x[j-1]*y[i-1])
    return tuple(out)

def phi(x,y,z):
    return dot(cross(x,y),z)

def mul(a,b):
    r,x = a[0],a[1:]
    t,y = b[0],b[1:]
    return (r*t-dot(x,y),)+tuple(r*v+t*u+w for u,v,w in zip(x,y,cross(x,y)))

def assoc(x,y,z):
    a,b,c = [(0,)+v for v in (x,y,z)]
    return tuple(l-r for l,r in zip(mul(mul(a,b),c),mul(a,mul(b,c))))

def gram(x,y,z):
    a,b,c = dot(x,x),dot(y,y),dot(z,z)
    p,q,r = dot(x,y),dot(y,z),dot(z,x)
    return a*b*c+2*p*q*r-a*q*q-b*r*r-c*p*p

def symbolic():
    x,y,z = [s.symbols(name+'1:8') for name in 'xyz']
    A = assoc(x,y,z)
    check('real part vanishes', s.expand(A[0]) == 0)
    residual = 4*gram(x,y,z)-4*phi(x,y,z)**2-dot(A,A)
    check('polynomial identity in 21 indeterminates', s.expand(residual) == 0)
    # Change one sign. This keeps the coordinate support but breaks the identity.
    saved = terms[-1]
    try:
        terms[-1] = (*saved[:3],-saved[3])
        a = assoc(x,y,z)
        check('single sign error detected',
              s.expand(4*gram(x,y,z)-4*phi(x,y,z)**2-dot(a,a)) != 0)
    finally:
        terms[-1] = saved

def ranks():
    # so(7) acting on phi, followed by the induced action A -> A|P mod P.
    planes = list(combinations(axes,3))
    basis = []
    for i,j in combinations(axes,2):
        m = s.zeros(7)
        m[i,j],m[j,i] = 1,-1
        basis.append(m)
    def action(m,p):
        return sum(phi(*(tuple(m[:,i]) if i == k else E[i] for i in p)) for k in p)
    D = s.Matrix([[action(m,p) for m in basis] for p in planes])
    K = s.Matrix.hstack(*D.nullspace())
    check('infinitesimal stabilizer of form', D.rank()==7 and K.cols==14)
    rows = []
    for p in planes:
        frame = [E[i] for i in p]
        score = phi(*frame)
        A = assoc(*frame)
        check('coordinate replay', dot(A,A)==4*(1-score**2))
        if score == 0:
            continue
        directions = [(i,j) for i in p for j in axes if j not in p]
        orbit = s.Matrix([[m[j,i] for m in basis] for i,j in directions])*K
        derivative = s.Matrix([assoc(*(E[j] if k==i else E[k] for k in p))
                               for i,j in directions]).T
        check('orbit rank', orbit.rank()==8)
        check('plane stabilizer dimension', len(orbit.nullspace())==6)
        check('associator differential rank', derivative.rank()==4)
        check('orbit fills kernel', derivative*orbit==s.zeros(8,14)
              and len(derivative.nullspace())==orbit.rank())
        rows.append(dict(axes=''.join(str(i+1) for i in p), signed_phi=score,
                         orbit=orbit.rank(), stabilizer=K.cols-orbit.rank(),
                         normal=derivative.rank()))
    check('coordinate support', len(rows)==7)
    return rows

def circle(m,n):
    # Exact rational unit circle parametrization.
    d=m*m+n*n
    return s.Rational(m*m-n*n,d),s.Rational(2*m*n,d)

def sweep():
    tally = Counter()
    for j in range(-13,14):
        a,b = circle(13,j)
        x,y = E[0],(0,a,0,b,0,0,0)
        for k in range(27):
            c,t = circle(26-k,k)
            z = (0,0,a*c,0,b*c,t,0)
            score,A = phi(x,y,z),assoc(x,y,z)
            check('orthonormal frame', [dot(u,v) for u in (x,y,z) for v in (x,y,z)]
                  == [1,0,0,0,1,0,0,0,1])
            check('signed calibration',score==c)
            check('associator norm squared',dot(A,A)==4*t*t)
            check('squared defect',1-score**2==dot(A,A)/s.Integer(4))
            tally['positive' if score==1 else 'reversed' if score==-1 else 'nonassociative']+=1
    return dict(tally)

if __name__ == '__main__':
    symbolic()
    rows = ranks()
    frames = sweep()
    print(json.dumps(dict(study='GA-027', predecessor_blob='d2cf5877b423cb8d0b89b4288de9ccff81ef8442',
                          arithmetic='exact integers, rationals and polynomials',
                          coordinate_planes=rows, rational_frames=frames, passed=dict(checks),
                          total=sum(checks.values()), failed=0), indent=2))
