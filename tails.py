"""Derive, from a known-good machine, which bits can stand below each program letter in the address window.
Output: letter index, then the bit strings (from the leaf downwards; everything below is ones)."""
import sys; sys.path.insert(0, '.')
from verify import *
def tails(path, addr):
    t, n = load(path); _, _, w, _ = boot(t, n, addr); todo = deque([(127, 39, tuple(w), True)]); seen = set(); T = {k: set() for k in 'ABCZ*+'}; top = set()
    while todo:
        q, j, w, launch = todo.popleft(); x = list(w); snap = None; dec = False
        while q != n and j >= 0:
            if q == 127 and j == 39 and snap is None: snap = x[:]
            if q == 117 and j == 30 and x[j] == 0: dec = True; top.add(tuple(x[30:]))
            elif dec and q in (69, 61, 60, 62, 52):
                c = {61: 'C', 60: 'Z', 62: '*', 52: '+'}.get(q) or 'AB'[x[j + 1]]; dec = False
                T[c].add(''.join(map(str, snap[j::-1])).rstrip('1'))
            a, d, q = t[2 * q + x[j]]; x[j] = a; j += d
        if q == n: continue
        for r in ((25,) if q < 16 else (25, 26)):
            k = (r, 0, tuple(x), False)
            if k not in seen: seen.add(k); todo.append(k)
    return T, top
T, top = tails('input/Z191.tm', 342); T2, top2 = tails('input/PRA144.tm', 598)
print({k: (len(T[k]), T[k] == T2[k]) for k in T}, 'upper cells', top, top == top2)
for k in 'ABCZ*+': T[k] |= T2[k]
with open('input/tails.txt', 'w', newline='\n') as f:
    f.write('upper ' + ''.join(map(str, next(iter(top)))) + '\n')
    for k in 'ABCZ*+': f.write(k + ' ' + ' '.join(sorted((x or '-') for x in T[k])) + '\n')
