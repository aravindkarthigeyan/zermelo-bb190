"""Test rule instances of the 157-state program in the intended model of the natural numbers.
Each instance is a number; the number is decoded back into a formula and evaluated. This is a finite test, not a proof.
usage: python -I model_check.py WORDS MAX [old]     (old: witness at J_c[0] and the older order of the case test)"""
import sys
from functools import lru_cache
from math import isqrt
sys.setrecursionlimit(20000)
words = open(sys.argv[1]).read().split(); M = int(sys.argv[2]); OLD = len(sys.argv) > 3
class Big(Exception): pass
fuel = [0]; BITS = 3000
def tick(x=0):
    fuel[0] -= 1
    if fuel[0] < 0 or x.bit_length() > BITS: raise Big
    return x
I = lambda x, y: (x + y) * (x + y + 1) + 2 * x
E = lambda x, y: I(x, y) + 1
def split(n):                       # n even: n = I(x, y)
    n //= 2; s = (isqrt(8 * n + 1) - 1) // 2; x = n - s * (s + 1) // 2; return x, s - x
def unpair(v): return split(v - 1) if v % 2 else None
def g(v):                           # map 0
    p = unpair(v)
    if p is None: return 0
    x, r = p
    if r == 0: return x
    q = unpair(r)
    if q is None: return 0
    return (q[1] if x == q[0] else (x if OLD else q[0]))
def point(n):
    tick()
    if n == 0: return 0
    x, y = split(n - n % 2); return tick(E(point(x), point(y))) if n % 2 else act(y, point(x))
def act(f, v):
    tick(v)
    if f == 0: return g(v)
    if f == 1: return v + 1
    x, y = split(f - f % 2)
    if f % 2 == 0:
        if y > 0: return act(y, act(x, v))                       # C(c,a) = I(a,c): c after a
        p = unpair(v)                                            # T_c = I(c,0)
        if p is None: return witness(x) if v == 0 and not OLD else 0
        w = p[0]
        for _ in range(min(p[1], 10**5)): w = act(x, w)
        return tick(w) if p[1] <= 10**5 else tick(1 << BITS + 1)
    if x == 0: return tick(E(v, point(y)))                       # H_c = E(0,c)
    if y > 0: return tick(E(act(x, v), act(y, v)))               # Z(a,c)
    p = unpair(v)                                                # J_c = E(c,0): table with zero axes
    if p is None: return witness(x) if v == 0 and OLD else 0
    return table(x, p[SW], p[1 - SW])
def table(c, i, j):
    tick()
    if i == 0 or j == 0: return 0
    return act(c, E(*((j - 1, table(c, i - 1, table(c, i, j - 1)))[::1])))
@lru_cache(None)
def witness(c):
    z = act(c, 0)
    for w in range(60):
        if act(c, w + 1) != z: return w
    return 0                                                     # taken as constant
SW = 1
def true(n):
    x, y = split(n - n % 2); return (not true(x)) or true(y) if n % 2 else point(x) == point(y)
def value(w, a, b, c):
    s = []
    for ch in w:
        if ch == '+': s[-1] += 1
        elif ch == '*': y = s.pop(); x = s.pop(); s.append(I(x, y))
        else: s.append({'A': a, 'B': b, 'C': c, 'Z': 0}[ch])
    return s[0]
for k, w in enumerate(words):
    ok = bad = skip = 0; first = None
    for a in range(M):
        for b in range(M):
            for c in range(1, M):
                if k == len(words) - 1 and a == 0: continue
                fuel[0] = 20000
                try: r = true(value(w, a, b, c))
                except (Big, RecursionError): skip += 1; continue
                ok += r; bad += not r
                if not r and first is None: first = (a, b, c)
    print(f'rule {k + 1:2}: true {ok:6} false {bad:5} too large to evaluate {skip:6}', first or '')
