"""Replay the finite data of R157.  Run from this directory:  python -B -I -S verify.py [LAYOUT TABLE WORDS]

Standard library only. The script
 1. checks the word file by printing it from the ten equations;
 2. rebuilds the table from the signed layout and compares every line;
 3. checks the scans and the thirteen local rewrites that carry the register file lemma;
 4. runs the table from blank tape to the seven-slot cut and compares the whole tape;
 5. follows the table through every site of the register program, with joined positivity sets and again
    with individual masks, over both outcomes of each request;
 6. evaluates the launch blocks.
These are finite checks. The statements about unbounded histories are proved in the paper."""
import sys
from collections import deque
from hashlib import sha256
SLOTS = 'OTRBCLSW'
TARGET = [k.split() for k in """
states 157
letters 181
antecedents 0 1 0 1 0 0 0 2 0 0
cut 432506 581
joined 2519 2276 3701 34 2 3 351
masks 166554 3490 351
launch 100 342 33873298534585837538366954285461283653090903912210729116109824639326835688869541293732651589591716253403504001954348108926958509633935769299031415365925576319373486471864771991840471464249988502835686122511962 35253431248154 903
""".strip().splitlines()]
EXPECT = {k: v for k, *v in TARGET}
# retained transitions: state.read write move successor (H is halt)
KEPT = """
0.01R38 0.10L22 1.01R1 1.11L46 2.01R4 2.10L47 3.00R26 3.11L4 4.00R6 4.10R5 5.00R32 5.11L5 6.00R3 6.11R6 7.00L47
7.11L7 8.00L7 8.11L8 9.00L8 9.11L9 10.00L9 10.11L10 11.00L10 11.11L11 12.00L11 12.11L12 13.00L12 13.11L13 14.00L13
14.11L14 15.00L14 15.11L15 16.00L3 16.11L16 17.00L16 17.11L17 18.00L17 18.11L18 19.00L18 19.11L19 20.00L19 20.11L20
21.00L20 21.11L21 22.00L21 22.11L22 23.00L22 23.11L23 24.00L23 24.11L24 25.00R28 25.11R25 26.01R27 26.11R26 27.01R27
27.10L25 28.00L29 28.11R25 29.00R30 29.11L31 30.00R29 30.11R29 31.00L45 31.11L28 32.01R31 32.11L2 33.01R13 33.10R24
34.01L14 34.10L17 35.01L13 35.10L17 36.00R115 36.11L125 37.00L35 37.11L0 38.01R8 38.11R38 39.01R35 39.11L37 40.11L119
41.00L34 41.11L36 42.00L33 42.11L51 43.01L22 43.10L44 44.00LH 44.11L39 45.00R25 45.11L65 46.00L43 46.10L21 47.01L2
47.11L47 48.00L61 48.11L1 49.01L9 49.10L20 50.01R49 50.10L13 51.00L50 51.10R75 52.00R12 52.11L66 53.00L54 53.10L9
54.01L22 54.11L57 55.00L18 55.11L92 56.00R37 56.10L18 57.00L56 57.11L0 58.00L34 58.11L53 59.01L15 59.10L17 60.00L58
60.11L33 61.00L42 62.00L68 62.11L41 63.00L118 64.00L51 64.11L60 65.00L65 65.11L127 66.01R75 66.10L9 67.00L66 67.10L17
68.00L67 68.11R60 69.00L92 69.11L64 75.00R93 75.11L22 76.00L40 76.10L19 92.01R52 92.10L22 93.00L49 93.11R22 111.00L48
111.11L76 112.00L126 112.11L113 113.01L126 113.10L55 114.00L39 114.10L24 115.00L59 115.11L114 116.00L92 116.11L115
117.10L12 118.01L19 118.11L117 119.00L63 119.10L19 120.00L112 121.00L36 121.11L55 122.00L58 122.11L121 123.00L122
123.10L123 124.00L116 124.11L123 125.01R46 125.11R68 126.01R1 126.11L49 127.01L120 127.11L128 128.00L129 128.11L124
129.00L111 129.11L116
"""
HASHES = {'R157.tm': 'a56d8010aea3e3f99c1c063bc6a0ac4c6c5905ff088a5dd15c02a78afc4aa58c', 'R157.word': '731287b71dde8e0b9bc2f9d07ffa1d4745319bde1497e5f12782c5572b2bfcec'}
def equations():
    """The ten rules of the paper, printed as postfix words."""
    I = lambda x, y: x + y + '*'; E = lambda x, y: I(x, y) + '+'
    a, b, c, o = 'ABCZ'; one = o + '+'; at = lambda f, x: I(x, f); S = lambda x: at(one, x); P = E
    T, J, H = I(c, o), E(c, o), E(o, c); L = lambda x: at(c, x); h = at(T, o)
    D = lambda x, y, z: at(o, P(y, P(x, z))); N = lambda x: at(T, P(b, x)); B = lambda i, j: at(J, P(j, i))
    eq = I; to = E
    return [eq(L(h), D(L(o), L(S(h)), L(b))), to(eq(c, b), eq(at(a, c), at(a, b))), eq(at(T, P(b, o)), b),
            to(eq(c, a), eq(P(b, a), at(H, b))), eq(at(I(a, c), b), L(at(a, b))), eq(N(S(a)), L(N(a))),
            eq(b, D(a, a, b)), to(eq(c, b), to(eq(c, a), eq(b, a))),
            eq(B(S(a), S(b)), L(P(b, B(a, B(S(a), b))))), eq(P(at(a, b), at(c, b)), at(E(a, c), b))]
def check_words(words): assert words == equations(), 'words differ from the equations'

def text(path): return open(path, encoding='ascii', newline='').read().replace('\r\n', '\n')
def digest(path): return sha256(text(path).encode()).hexdigest()
def flat(tree): return tree.replace('(', '').replace(')', '')

def connect(layout, words):
    """Table from the signed layout. A negative successor moves right instead of left."""
    f = layout.split(); order = [x.split('.') for x in f[0].split(',') if x]
    assert [(int(i), v) for i, v in order] == [(i, '0') for i in range(len(words))], 'row choices'
    assert flat(f[1]) == ''.join(words), 'leaves'
    cost, entry, header, reset, comparator, *wire = map(int, f[2:])
    assert comparator == -1 and 2 * cost == len(wire) + 2
    n = 93 + cost
    label = [69, 69, 61, 60, 62, 52] + [q for q in range(70, 111) if q not in (75, 76, 92, 93)] + list(range(130, n))
    table = {}
    for item in KEPT.split():
        q, r = item.split('.'); table[int(q), int(r[0])] = (int(r[1]), r[2], n if r[3:] == 'H' else int(r[3:]))
    def put(q, b, w, d, u): assert (q, b) not in table; table[q, b] = (w, d, u)
    for k, x in enumerate(wire):
        b = k % 2; assert abs(x) not in ((1, 2), (0, 5))[b], 'leaf read on the wrong bit'
        put(label[6 + k // 2], b, b, 'R' if x < 0 else 'L', label[abs(x)])
    last = label[-1]
    put(117, 0, 0, 'L', label[entry]); put(63, 1, 1, 'L', label[header]); put(61, 1, 1, 'R', label[reset])
    put(40, 0, 0, 'L', last); put(last, 0, 0, 'L', 120); put(last, 1, 1, 'L', 69); put(120, 1, 1, 'L', 62)
    assert len(table) == 2 * n
    return ''.join(f'{q} {b} {table[q, b][0]} {table[q, b][1]} {table[q, b][2]}\n' for q in range(n) for b in (0, 1))

def parse(table):
    t = []
    for i, line in enumerate(table.splitlines()):
        q, b, w, d, u = line.split(); assert (int(q), int(b)) == divmod(i, 2) and w in '01' and d in 'LR'
        t.append((int(w), 1 if d == 'R' else -1, int(u)))
    n = len(t) // 2; assert len(t) == 2 * n and all(0 <= u <= n for _, _, u in t)
    assert [(i, x) for i, x in enumerate(t) if x[2] == n] == [(88, (0, -1, n))], 'halt edge'
    return t, n

LOCAL = """3 01 1 3 6 01 2|3 11 1 7 5 10 2|3 001 0 4 25 010 2|47 0 0 1 2 1 -1|2 11 0 1 47 01 -1|2 001 1 2 5 010 3|5 01 1 5 5 10 2
5 001 1 4 5 010 3|5 0001 1 4 25 0011 3|6 01 0 3 6 01 1|6 00 0 2 26 00 2|25 01 0 2 25 01 2|25 001 0 9 25 001 3"""
def local(t):
    for case in LOCAL.replace('\n', '|').split('|'):
        q, x, i, moves, q1, y, i1 = case.split(); q, i = int(q), int(i); x = list(map(int, x))
        for k in range(int(moves)):
            assert 0 <= i < len(x), 'local read'; x[i], d, q = t[2 * q + x[i]]; i += d
        assert (q, i, ''.join(map(str, x))) == (int(q1), int(i1), y), ('local rewrite', case)
    for q in [*range(7, 25), 47]: assert t[2 * q + 1] == (1, -1, q), 'left scan'
    for q in (6, 25, 26): assert t[2 * q + 1] == (1, 1, q), 'right scan'
    for q in range(7, 25): assert t[2 * q] == (0, -1, {7: 47, 16: 3}.get(q, q - 1)), 'selector'

def boot(t, n):
    tape, q, h, moves = set(), 0, 0, 0
    while moves != int(EXPECT['cut'][0]):
        assert q != n; b = h in tape; w, d, q = t[2 * q + b]; (tape.add if w else tape.discard)(h); h += d; moves += 1
    regs, pad, address = (0, 0, 9, 0, 31, 0, 49), 444, 342
    window = [int(c) for c in format(2 ** 40 - 1 - address, '040b') + '1000101011']
    left = '1' * pad + '00' + ''.join('1' * (v + 1) + '0' for v in regs)
    want = {j - 49 for j, c in enumerate(window) if c} | {-50 - j for j, c in enumerate(left) if c == '1'} | {3}
    assert (q, h) == (127, -10) and tape == want, 'cut'
    return tuple(window), regs, len(tape)

def program(words):
    """Register program: ('+', slot, next) or ('-', slot, next if positive, next if zero)."""
    code, name = [], {}
    here = lambda: len(code)
    def inc(r, to=None): code.append(['+', r, here() + 1 if to is None else to])
    def dec(r, yes=None, no=None): code.append(['-', r, here() + 1 if yes is None else yes, no])
    def move(x, to, out=None):
        a = here(); dec(x, None if to else a, a + 1 + len(to) if out is None else out)
        for i, r in enumerate(to): inc(r, a if i == len(to) - 1 else None)
    def split(x): a = here(); dec(x, None, a + 6); dec('L', None, a + 3); inc('O', a); move('O', 'L'); inc('L', a); move('O', x)
    def pack(to, out=None):
        a = here(); inc('T'); dec('L', None, a + 3); inc('O', a); move('T', 'L'); dec('L', a + 1, a + 6); move('O', to, out)
    def letters(w):
        for c in w:
            if c == '+': inc('T')
            elif c == '*': split('S'); pack('TT')
            else:
                move('S', 'L'); pack('S')
                if c != 'Z': r = {'A': 'R', 'B': 'B', 'C': 'C'}[c]; move(r, 'LT'); move('L', r)
    def at(k): name[k] = here()
    at('fetch'); split('W'); move('L', 'R'); split('W'); move('L', 'B'); dec('R', None, 'observe')
    at('select'); dec('R', None, 'compare'); letters('Z')
    at('entry'); letters('C*+')
    at('block'); inc('C'); letters(''.join(words)); dec('R', 'block', 'compare')
    at('compare'); letters('B*')
    at('cache'); dec('C', None, 'empty'); dec('T', 'cache', 'final')
    at('empty'); move('B', 'TT'); dec('T', 'cache', 'final')
    at('final'); move('B', 'T'); dec('C', 'select', 'observe')
    at('observe'); dec('C', None, 'clear'); dec('C', None, 'clear'); dec('C', 'clear', 'stop')
    at('clear'); move('C', ''); split('S'); move('L', 'C'); dec('S', None, 'reset'); inc('O'); move('O', 'S', 'fetch')
    at('reset'); move('T', '')
    at('again'); inc('T'); dec('C', None, 'done'); inc('W', 'again')
    at('done'); pack('S', 'fetch'); at('stop')
    code = [tuple(name.get(x, x) if i > 1 else x for i, x in enumerate(op)) for op in code]
    assert name['entry'] == 32 and name['fetch'] == 0
    return code, 32

class Phases:
    def __init__(self, t, n): self.t, self.n, self.memo, self.longest = t, n, {}, 0
    def leave(self, q, j, x):
        key = q, j, x
        if key not in self.memo:
            y, moves, seen = list(x), 0, 20000
            while q != self.n and j >= 0:
                assert j < 50 and moves < seen, 'window'; y[j], d, q = self.t[2 * q + y[j]]; j += d; moves += 1
            assert q == self.n or y[0] == 1, 'cap'; self.memo[key] = q, tuple(y), moves
        return self.memo[key]
    def run(self, q, j, x, want, may):
        """Follow one phase to the wanted request; other tests must be of slots known to be zero."""
        moves, extra = 0, []
        while True:
            q, x, k = self.leave(q, j, x); moves += k; self.longest = max(self.longest, moves)
            if q == want: return x, extra
            assert q != self.n and 17 <= q < 24 and not may >> q - 17 & 1, ('request', q, want)
            extra.append(SLOTS[q - 17]); assert len(extra) <= 2; q, j = 26, 0

def simulate(t, n, words, window):
    code, entry = program(words); stop = len(code); slot = [1 << SLOTS.index(op[1]) for op in code]
    want = [(8 if op[0] == '+' else 17) + SLOTS.index(op[1]) for op in code] + [n]
    first = sum(1 << SLOTS.index(r) for r in 'RCSW')
    def after(pc, may):
        op = code[pc]
        if op[0] == '+': return [(25, op[2], may | slot[pc])]
        return [(25, op[2], may)] * bool(may & slot[pc]) + [(26, op[3], may & ~slot[pc])]
    upper, todo = {entry: first}, [entry]
    while todo:
        pc = todo.pop()
        if pc == stop: continue
        for _, p, m in after(pc, upper[pc]):
            if p not in upper or m & ~upper[p]: upper[p] = upper.get(p, 0) | m; todo.append(p)
    P = Phases(t, n); queue = deque([(127, 39, window, entry, first)]); issued, count, extras = {}, 0, []; halts = 0
    while queue:
        q, j, x, pc, may = queue.popleft(); assert not may & ~upper[pc]; count += 1
        x, e = P.run(q, j, x, want[pc], may); extras += e
        if pc == stop: halts += 1; continue
        assert issued.setdefault(pc, x) == x, 'issued window'
        if (pc,) in issued: continue
        issued[pc,] = 1
        queue.extend((r, 0, x, p, m) for r, p, m in after(pc, upper[pc]))
    windows = {x for pc, x in issued.items() if type(pc) is int}
    assert halts == 1 and all(pc in issued for pc in range(stop)), 'coverage'
    joined = [stop, len(windows), count, extras.count('L'), extras.count('C'), extras.count('O'), P.longest]
    assert len(extras) == sum(joined[3:6])
    Q = Phases(t, n); queue = deque([(127, 39, window, entry, first)]); seen, triples = set(queue), set()
    while queue:
        q, j, x, pc, may = queue.popleft(); x, _ = Q.run(q, j, x, want[pc], may)
        if pc == stop: continue
        assert x == issued[pc]; triples.add((pc, may))
        for r, p, m in after(pc, may):
            z = r, 0, x, p, m
            if z not in seen: seen.add(z); queue.append(z)
    return joined, [len(triples), len(Q.memo), Q.longest]

def pair(x, y): return (x + y) * (x + y + 1) // 2 + y
def value(word, a, b, c):
    s = []
    for ch in word:
        if ch == '+': s[-1] += 1
        elif ch == '*': y = s.pop(); x = s.pop(); s.append(2 * pair(y, x))
        else: s.append({'A': a, 'B': b, 'C': c, 'Z': 0}[ch])
    assert len(s) == 1; return s[0]
def tree(word):
    s = []
    for ch in word:
        if ch == '+': s.append(('+', s.pop()))
        elif ch == '*': y = s.pop(); x = s.pop(); s.append(('*', x, y))
        else: s.append((ch,))
    return s[0]
def antecedents(word):
    x, k = tree(word), 0
    while x[0] == '+': assert x[1][0] == '*' and x[1][1][0] == '*', 'antecedent'; x = x[1][2]; k += 1
    assert x[0] == '*'; return k
def launch(words):
    F = [value(w, a, 0, 41 - a) for a in range(9, -1, -1) for w in words]
    header = 2 * pair(31, 0) + 1; assert 2 not in [x + 1 for x in F[:-2] + [header]] + [6]
    assert header == 993 and pair(6, pair(2, 0)) == 48 and F[-1] >= 41 and 'C' in words[-1]
    return [len(F), min(F[:-2]), F[-2], F[-1], max(F).bit_length()]

def replay(layout, table, word, hashes=True):
    words = word.split(); check_words(words)
    assert connect(layout, words) == table, 'layout does not give the table'
    t, n = parse(table); local(t); window, regs, ones = boot(t, n)
    joined, masks = simulate(t, n, words, window)
    got = {'states': [n], 'letters': [sum(map(len, words))], 'antecedents': [antecedents(w) for w in words],
           'cut': [int(EXPECT['cut'][0]), ones], 'joined': joined, 'masks': masks, 'launch': launch(words)}
    return got

if __name__ == '__main__':
    assert __debug__
    L, T, W = sys.argv[1:4] if len(sys.argv) > 3 else ('R157.layout', 'R157.tm', 'R157.word')
    got = replay(text(L), text(T), text(W))
    for k, v in got.items(): print(f'{k:12}', *v)
    if len(sys.argv) < 4:
        assert {k: list(map(str, v)) for k, v in got.items()} == EXPECT, 'data differ from the paper'
        for p, h in HASHES.items(): assert digest(p) == h, p
        print('PASS')
