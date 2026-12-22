"""Good starting trees: choose the decoder tree whose distinct subtrees are fewest, by reweighted dynamic programming.
A piece of program text always gets the same subtree, and a subtree used k times costs about 1/k per use.
usage: python -I seedtree.py WORDS SECONDS PROCS OUTPREFIX [KEEP]"""
import sys, random, time
import numpy as np
from collections import Counter
from multiprocessing import Pool
sys.setrecursionlimit(10000)
INF = 1e9; AB = str.maketrans('AB', 'BA'); AC = str.maketrans('AC', 'CA')
def tree(s, w, rnd, noise):
    n = len(s); cut = {}
    left = np.full((n + 1, n + 1), INF); right = np.full((n + 1, n + 1), INF)    # cost as first child (bit 1) / second child (bit 0)
    for i, c in enumerate(s):
        if c not in 'A+': left[i, i + 1] = 0
        if c not in 'BC': right[i, i + 1] = 0
    ran = rnd.random((n + 1, n + 1)) * noise
    for d in range(2, n + 1):
        for i in range(n - d + 1):
            j = i + d; v = left[i, i + 1:j] + right[i + 1:j, j]
            k = int(v.argmin()); q = v[k]
            if q >= INF: continue
            t = s[i:j]; q += w.get(t, 1.0) + (ran[len(t), hash(t) % (n + 1)] if noise else 0)
            left[i, j] = right[i, j] = q; cut[i, j] = i + 1 + k
    return cut if (0, n) in cut else None
def distinct(s, cut):
    seen, roles, todo = Counter(), set(), [(0, len(s), 0)]
    while todo:
        i, j, b = todo.pop()
        if j - i == 1: continue
        t = s[i:j]; seen[t] += 1; roles.add((t, b)); k = cut[i, j]; todo += [(i, k, 1), (k, j, 0)]
    return seen, roles
def show(s, cut, i, j): return s[i] if j - i == 1 else '(' + show(s, cut, i, cut[i, j]) + show(s, cut, cut[i, j], j) + ')'
def text(words, o): return ''.join(words[i].translate(AC if i == len(words) - 1 else AB) if v else words[i] for i, v in o)
def solve(s, rnd, iters):
    w, best = dict(LIB), None
    for it in range(iters):
        cut = tree(s, w, rnd, 0.25 * (1 - it / iters))
        if cut is None: return None
        seen, roles = distinct(s, cut); a, b = sum(x[1] for x in roles), len(roles); b -= a
        q = len(seen) + 0.5 * max(a, b) + 0.1 * (a + b)
        if best is None or q < best[0]: best = (q, len(seen), max(a, b), show(s, cut, 0, len(s)))
        f = 0.12 + 0.88 * it / iters; w = {t: 0.95 / c for t, c in seen.items()}
        for t in LIB: w[t] = min(w.get(t, 1), f)
    return best
LIB = {}
def library(paths):
    for p in paths:
        st = []
        for ch in open(p).read().split()[1]:
            if ch == ')': r = st.pop(); l = st.pop(); st.pop(); st.append(l + r); LIB[l + r] = 0.12
            else: st.append(ch)
def base_order(words, ref, r):
    # rows shared with the reference machine keep its order and orientation; others go to random places
    ref = open(ref).read().split(); n = len(words); o = []; canon = lambda w: min(w, w.translate(AB))
    for x in ref[:-1]:
        for i, w in enumerate(words[:-1]):
            if canon(w) == canon(x): o.append((i, w != x))
    for i in range(n - 1):
        if i not in [k for k, _ in o]: o.insert(r.randrange(len(o) + 1), (i, r.random() < .5))
    return o + [(n - 1, words[-1] != ref[-1])]
def job(a):
    words, secs, seed, refs = a; r = random.Random(seed); rnd = np.random.default_rng(seed); end = time.time() + secs; n = len(words); out = []
    o = [(i, r.random() < .5) for i in range(n - 1)]; r.shuffle(o); o.append((n - 1, r.random() < .5)); 
    if refs: k = refs[seed % len(refs)]; library([x + '.layout' for x in refs]); o = base_order(words, k + '.word', r)
    cur = solve(text(words, o), rnd, 10) 
    while time.time() < end:
        p = list(o); m = r.random()
        if m < .5: i = r.randrange(n); p[i] = (p[i][0], not p[i][1])
        elif m < .75: x = p.pop(r.randrange(n - 1)); p.insert(r.randrange(n - 1), x)
        else: i, j = r.randrange(n - 1), r.randrange(n - 1); p[i], p[j] = p[j], p[i]
        b = solve(text(words, p), rnd, 6)
        if b and (cur is None or b[0] <= cur[0] + 0.5 * -np.log(r.random() + 1e-9) * .8): cur, o = b, p; out.append((b, p))
    return sorted(out, key=lambda x: x[0][0])[:4]
if __name__ == '__main__':
    words = open(sys.argv[1]).read().split(); secs, procs = float(sys.argv[2]), int(sys.argv[3]); keep = int(sys.argv[5]) if len(sys.argv) > 5 else 12
    with Pool(procs) as P: res = [x for l in P.map(job, [(words, secs, 1000 + i, sys.argv[6:]) for i in range(procs)]) for x in l]
    seen, k = set(), 0
    for b, p in sorted(res, key=lambda x: x[0][0]):
        if b[3] in seen: continue
        seen.add(b[3]); k += 1; open(f'{sys.argv[4]}_{k}.layout', 'w', newline='\n').write(''.join(f'{i}.{int(v)},' for i, v in p) + ' ' + b[3] + '\n')
        if k <= 6: print('distinct subtrees', b[1], 'largest side', b[2])
        if k == keep: break
