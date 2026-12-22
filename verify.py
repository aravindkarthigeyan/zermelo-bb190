"""Independent check that two machines of the register-controller family halt together on the blank tape.

usage: python -I verify.py OLD.tm NEW.tm ADDRESS

It shares no code with the search. The decoders may be completely different; what is compared is the
sequence of register requests.
 1. FILE    Both tables use identical transitions for every register operation, those operations obey
            their contract, and a failed test of a present register changes nothing.
 2. START   Both reach the same tape, head and state at the startup checkpoint.
 3. LOCKSTEP Explore all pairs (window of OLD, window of NEW, registers that may be nonzero) under both
            possible answers to each request. A test of a register that is certainly zero is answered
            "zero" at once. After that both must make the same request, or both must halt.
Hence, by induction on requests, the two files are always equal and NEW halts iff OLD halts.
"""
import sys, itertools
from collections import deque
SLOTS = 'OTRBCLSW'

def load(p):
    t = []
    for i, l in enumerate(open(p)):
        q, b, w, d, u = l.split()
        assert (int(q), int(b)) == divmod(i, 2) and w in '01' and d in 'LR'
        t.append((int(w), 1 if d == 'R' else -1, int(u)))
    n = len(t) // 2
    assert len(t) == 2 * n and all(0 <= u <= n for _, _, u in t)
    assert [i for i, x in enumerate(t) if x[2] == n] == [88], 'exactly one halting transition, from (44,0)'
    return t, n

def boot(t, n, addr):
    tape, q, h, k = {}, 0, 0, 0
    bits = [1 - (addr >> i & 1) for i in range(39, -1, -1)] + [1, 0, 0, 0, 1, 0, 1, 0, 1, 1]
    while k < 700000:
        if q == 127 and h == -10 and [tape.get(i - 49, 0) for i in range(50)] == bits:
            ones = {i for i, v in tape.items() if v}
            left = []; i = -50
            while i >= min(ones): left.append(tape.get(i, 0)); i -= 1
            regs = [len(x) - 1 for x in ''.join(map(str, left)).split('00', 1)[1].split('0')[:7]]
            return k, ones, bits, regs
        assert q < n
        w, d, u = t[2 * q + tape.get(h, 0)]
        tape[h] = w; h += d; q = u; k += 1
    raise SystemExit('no checkpoint')

def file_check(t):
    used = {}
    for size in (8, 7):                      # 7: the last register is not installed yet
        for vals in itertools.product((0, 1, 3), repeat=size):
            for g in [*range(8, 16), *range(17, 25)]:
                s = g - 8 if g < 16 else g - 17
                if s >= size: continue
                f = [1, 1, 0, 0] + [x for v in vals for x in [1] * (v + 1) + [0]] + [0] * 12
                q, i, k = g, 0, 0
                while i >= 0:
                    e = 2 * q + f[i]; used[e] = t[e]
                    f[i], d, q = t[e]; i -= d; k += 1
                    assert k < 5000
                r = list(vals); ok = g < 16 or r[s] > 0
                if ok: r[s] += 1 if g < 16 else -1
                want = [1] * (3 if ok else 2) + [0, 0] + [x for v in r for x in [1] * (v + 1) + [0]]
                assert q == (25 if ok else 26) and f[:len(want)] == want and not any(f[len(want):]), 'file contract'
    return used

class Side:
    def __init__(s, t, n): s.t, s.n, s.longest, s.extra, s.memo = t, n, 0, 0, {}
    def phase(s, q, j, w):
        """Run inside the 50-cell window until the head leaves to the left, or halt."""
        key = (q, j, w)
        if key not in s.memo:
            x, k, t = list(w), 0, s.t
            while q != s.n and j >= 0:
                assert j < 50 and k < 20000, 'window escape'
                a, d, q = t[2 * q + x[j]]
                x[j] = a; j += d; k += 1
            assert q == s.n or x[0] == 1, 'cap'
            s.longest = max(s.longest, k); s.memo[key] = ('halt' if q == s.n else q, tuple(x))
        return s.memo[key]
    def request(s, q, j, w, may):
        for tests in range(60):
            q, w = s.phase(q, j, w)
            if q == 'halt': return q, w
            assert 8 <= q <= 15 or 17 <= q <= 24, q
            if q >= 17 and not may >> (q - 17) & 1: q, j = 26, 0; s.extra = max(s.extra, tests + 1); continue
            return q, w
        raise AssertionError('endless tests')

if __name__ == '__main__':
    (old, no), (new, nn), addr = load(sys.argv[1]), load(sys.argv[2]), int(sys.argv[3])
    fo, fn = file_check(old), file_check(new)
    assert fo == fn, 'file transitions differ'
    ko, to, w, regs = boot(old, no, addr); kn, tn, _, _ = boot(new, nn, addr)
    assert to == tn, 'checkpoint tapes differ'
    A, B = Side(old, no), Side(new, nn)
    may0 = sum(1 << i for i, v in enumerate(regs) if v) | 1 << 7
    start = (127, 39, tuple(w), tuple(w), may0); todo, seen, halts, pairs = deque([start]), {start}, 0, set()
    while todo:
        q, j, wa, wb, may = todo.popleft()
        ra, wa = A.request(q, j, wa, may); rb, wb = B.request(q, j, wb, may)
        assert ra == rb, ('requests differ', ra, rb, may)
        if ra == 'halt': halts += 1; continue
        pairs.add((ra, wa, wb))
        if ra <= 15: nxt = [(25, may | 1 << (ra - 8))]
        else: nxt = [(25, may), (26, may & ~(1 << (ra - 17)))]
        for r, m in nxt:
            x = (r, 0, wa, wb, m)
            if x not in seen: seen.add(x); todo.append(x)
    assert halts
    print(f'OK: {nn} states and {no} states halt together. startup {kn} vs {ko} steps, registers {dict(zip(SLOTS, regs))}; '
          f'{len(seen)} joint phase inputs, {len(pairs)} request points, longest phase {B.longest} vs {A.longest}, '
          f'extra tests {B.extra} vs {A.extra}; {len(fo)} file transitions identical')
