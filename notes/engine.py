"""GEOMETRIA x AKASHA / Notes A to N. Run: python engine.py
An Analytical-Engine simulator in the form of Ada Lovelace's Note G: numbered operations act on
numbered variable columns V1, V2, ... and write one column each. Every table printed in the manuscript's
Notes is defined here, run on its cases, and its stated result asserted. Known-bad variants (one
operation changed) must fail. Output is a deterministic JSON receipt. No network, no external input.
The Engine's own operations are + - x /. Note N also uses bitwise exclusive-or (^), which the Engine lacked.
"""
from fractions import Fraction as Fr
import itertools, json, math, random

def run(ops, V):
    V = dict(V)
    for op, a, b, out in ops:
        x = V[a] if isinstance(a, str) else a
        y = V[b] if isinstance(b, str) else b
        V[out] = {'+': lambda: x + y, '-': lambda: x - y, '*': lambda: x * y,
                  '/': lambda: x / y, '^': lambda: x ^ y}[op]()
    return V

rng = random.Random(1843)
fib = [0, 1]
for _ in range(60): fib.append(fib[-1] + fib[-2])

def det3(c):
    a, b, cc, d, e, f, g, h, i = [c['V%d' % j] for j in range(1, 10)]
    return a*(e*i - f*h) - b*(d*i - f*g) + cc*(d*h - e*g)

E_OPS = [('*','V5','V9','V10'),('*','V6','V8','V11'),('-','V10','V11','V12'),('*','V1','V12','V13'),
         ('*','V4','V9','V14'),('*','V6','V7','V15'),('-','V14','V15','V16'),('*','V2','V16','V17'),
         ('*','V4','V8','V18'),('*','V5','V7','V19'),('-','V18','V19','V20'),('*','V3','V20','V21'),
         ('-','V13','V17','V22'),('+','V22','V21','V23')]
H_OPS = [('*','V1','V3','V5'),('*','V2','V4','V6'),('+','V5','V6','V7'),('*','V7',2,'V8'),
         ('*','V2','V3','V9'),('*','V1','V4','V10'),('-','V9','V10','V11'),('*','V11',2,'V12'),
         ('*','V1','V1','V13'),('*','V2','V2','V14'),('*','V3','V3','V15'),('*','V4','V4','V16'),
         ('+','V13','V14','V17'),('+','V15','V16','V18'),('-','V17','V18','V19')]
H_OK = lambda V, c: V['V8']**2 + V['V12']**2 + V['V19']**2 == (V['V17'] + V['V18'])**2

# Note G, continued: the torus mesh of section 7.9 as a cycle. V1 = m (rings around the hole), V2 = n
# (samples around the tube). Before the cycle: 2n -> V7. Each pass adds one ring: n vertices, 2n edges,
# n faces, and counts V6 down. After m passes: V - E + F -> V9.
def g_loop(m):
    return ([('*','V2',2,'V7'), ('+','V1',0,'V6')] +
            [('+','V3','V2','V3'), ('+','V4','V7','V4'), ('+','V5','V2','V5'), ('-','V6',1,'V6')] * m +
            [('-','V3','V4','V8'), ('+','V8','V5','V9')])
G2_OK = lambda V, c: (V['V3'] == c['V1']*c['V2'] and V['V4'] == 2*c['V1']*c['V2']
                      and V['V5'] == c['V1']*c['V2'] and V['V6'] == 0 and V['V9'] == 0)

# Note N: the seven lines of the Interlude. V1..V7 hold the points 1..7; each operation XORs the first two
# points of a line into V8+k, and the statement is that the result equals the third point.
LINES = [(1,2,3),(1,4,5),(1,6,7),(2,4,6),(2,5,7),(3,4,7),(3,5,6)]
def n_ops(lines): return [('^','V%d' % a,'V%d' % b,'V%d' % (8+k)) for k,(a,b,_) in enumerate(lines)]
def n_ok(lines):
    def ok(V, c):
        pairs = set()
        for k,(a,b,cc) in enumerate(lines):
            if V['V%d' % (8+k)] != V['V%d' % cc]: return False
            pairs |= {frozenset(p) for p in itertools.combinations((a,b,cc), 2)}
        return len(lines) == 7 and len(pairs) == 21   # every pair of the 7 points on exactly one line
    return ok

NOTES = {
 'A': ([('-',0,'V1','V2'),('+','V1','V2','V3'),('-','V1','V2','V4')],
       lambda V,c: V['V3']==0 and V['V4']==2*c['V1'] and V['V1']==c['V1'] and V['V2']==-c['V1'],
       [{'V1':a} for a in (1,7,-13,1000)]),
 'C': ([('*','V3','V1','V4'),('*','V2','V2','V5'),('-','V4','V5','V6')],
       lambda V,c: V['V6']==(-1)**c['n'],
       [{'V1':fib[n-1],'V2':fib[n],'V3':fib[n+1],'n':n} for n in range(1,40)]),
 'D': ([('*','V1','V4','V5'),('*','V2','V3','V6'),('-','V5','V6','V7')],
       lambda V,c: V['V7']==c['V1']*c['V4']-c['V2']*c['V3'],
       [dict(zip(['V1','V2','V3','V4'],q)) for q in itertools.product(range(-2,3),repeat=4)]),
 'E': (E_OPS, lambda V,c: V['V23']==det3(c),
       [{'V%d' % j: rng.randint(-9,9) for j in range(1,10)} for _ in range(500)]),
 'F': ([('-','V1','V2','V5'),('+','V5','V3','V6'),('-','V6','V4','V7')], lambda V,c: V['V7']==0,
       [{'V1':16,'V2':32,'V3':24,'V4':8}]),
 'G': ([('*','V1','V1','V4'),('*','V4','V2','V5'),('*','V5','V3','V6'),('*','V6',4,'V7'),('*','V6','V3','V8'),('*','V8',2,'V9')],
       lambda V,c: abs(V['V7']-4*math.pi**2*c['V2']*c['V3'])<1e-9 and abs(V['V9']-2*math.pi**2*c['V2']*c['V3']**2)<1e-9,
       [{'V1':math.pi,'V2':R,'V3':r} for R,r in ((3,1),(5,2),(10,0.5))]),
 'H': (H_OPS, H_OK, [{'V%d' % j: rng.randint(-9,9) for j in range(1,5)} for _ in range(500)]),
 'I': ([('*','V1','V1','V3'),('*','V2','V2','V4'),('-','V3','V4','V5'),('*','V1','V2','V6'),('+','V6','V6','V7')],
       lambda V,c: abs(V['V5']-math.cos(2*c['t']))<1e-12 and abs(V['V7']-math.sin(2*c['t']))<1e-12,
       [{'V1':math.cos(t),'V2':math.sin(t),'t':t} for t in (0.1,0.7,math.pi/2,math.pi,2.5)]),
 'J': ([('/','V1','V2','V3')], lambda V,c: abs(V['V3']-2.1100)<5e-4, [{'V1':1239.84,'V2':587.6}]),
 'K': ([('*','V1',3,'V2'),('/','V2',2,'V3'),('-','V3','V1','V4'),('*','V3',2,'V5'),('/','V5','V4','V6')],
       lambda V,c: V['V6']==6, [{'V1':Fr(v)} for v in (2,10,1000,123456)]),
 'M': ([('-','V1',1,'V2'),('*','V1','V2','V3'),('/','V3',2,'V4'),('-','V4','V1','V5'),('-','V5',6,'V6')],
       lambda V,c: V['V4']==21 and V['V5']==14 and V['V6']==8, [{'V1':7}]),
}

receipt, total = {}, 0
for k, (ops, ok, cases) in NOTES.items():
    assert all(ok(run(ops, c), c) for c in cases), k
    receipt[k] = {'operations': len(ops), 'cases': len(cases)}; total += len(cases)
assert all(run([('+','V1','V2','V3'),('+','V2',0,'V1'),('+','V3',0,'V2')]*(n-1),{'V1':0,'V2':1})['V2']==fib[n] for n in range(2,50))
receipt['B'] = {'operations': 3, 'cycle': True, 'cases': 48}; total += 48
Lr = run([('/','V1',2,'V1'),('+','V2',1,'V2')]*20, {'V1':2**20,'V2':0}); assert Lr['V1']==1 and Lr['V2']==20
receipt['L'] = {'operations': 2, 'cycle': True, 'cases': 1}; total += 1
g_cases = [{'V1':m,'V2':n,'V3':0,'V4':0,'V5':0} for m,n in ((3,3),(5,4),(48,36),(100,7))]
assert all(G2_OK(run(g_loop(c['V1']),c),c) for c in g_cases)
G48 = run(g_loop(48), g_cases[2])
receipt['G_continued'] = {'operations_per_pass': 4, 'cycle': True, 'cases': len(g_cases),
                          'mesh_48x36': {'vertices': G48['V3'], 'edges': G48['V4'], 'faces': G48['V5'], 'V-E+F': G48['V9']}}
total += len(g_cases)
n_case = {'V%d' % i: i for i in range(1,8)}
assert n_ok(LINES)(run(n_ops(LINES), n_case), n_case)
receipt['N'] = {'operations': 7, 'cases': 1, 'lines': [''.join(map(str,l)) for l in LINES], 'pairs_covered': 21}; total += 1

# known-bad: each must FAIL
bad = {
 'D: op 3 changed to +': all(run([('*','V1','V4','V5'),('*','V2','V3','V6'),('+','V5','V6','V7')],c)['V7']==c['V1']*c['V4']-c['V2']*c['V3'] for c in NOTES['D'][2]),
 'E: op 14 changed to -': all(run(E_OPS[:-1]+[('-','V22','V21','V23')],c)['V23']==det3(c) for c in NOTES['E'][2]),
 'H: op 7 changed to +': all(H_OK(run(H_OPS[:6]+[('+','V9','V10','V11')]+H_OPS[7:],c),c) for c in NOTES['H'][2]),
 'N: line 356 replaced by 256': n_ok(LINES[:6]+[(2,5,6)])(run(n_ops(LINES[:6]+[(2,5,6)]), n_case), n_case),
 'G continued: one pass dropped': G2_OK(run(g_loop(47), g_cases[2]), g_cases[2]),
}
assert not any(bad.values()), bad

print(json.dumps({'study': 'Notes A to N', 'form': "Lovelace's Note G: operations on variable columns",
                  'notes': receipt, 'cases_total': total,
                  'known_bad_detected': {k: (not v) for k, v in bad.items()}, 'failed': 0}, indent=2))
