"""Check a machine against the abstract register program for a given word list.

usage: python -I verify_program.py MACHINE.tm WORDS ADDRESS [ORIGINAL_WORDS]

Used when rows are reordered or have variables swapped, so the request sequence differs from the old machine.
The register program below is written from the published description of the controller (Fusion design, R. Gutin;
E. Glazer's joint-routing paper) and is itself tested by running it against the published tables.
With ORIGINAL_WORDS it also checks that the new list is a permitted rearrangement and that launch is safe.
"""
import sys; sys.path.insert(0, '.')
from verify import load, boot, file_check, Side, SLOTS, deque

def program(words):
    """Instructions: ('+',r,next) or ('-',r,next_if_positive,next_if_zero)."""
    code, name = [], {}
    here = lambda: len(code)
    def inc(r, to=None): code.append(['+', r, here() + 1 if to is None else to])
    def dec(r, yes=None, no=None): code.append(['-', r, here() + 1 if yes is None else yes, no])
    def move(src, dst, out=None):                      # while src: src--, every dst++
        a = here(); dec(src, a if not dst else None, a + 1 + len(dst) if out is None else out)
        for i, d in enumerate(dst): inc(d, a if i == len(dst) - 1 else None)
    def unpair(r):                                     # r = pair(x,y): r := x, L := y (with O scratch)
        a = here(); dec(r, None, a + 6); dec('L', None, a + 3); inc('O', a); move('O', 'L'); inc('L', a); move('O', r)
    def pair(dst, out=None):                           # pair T and L into dst
        a = here(); inc('T'); dec('L', None, a + 3); inc('O', a); move('T', 'L'); dec('L', a + 1, a + 6); move('O', dst, out)
    def letters(w):
        for c in w:
            if c == '+': inc('T')
            elif c == '*': unpair('S'); pair('TT')
            else:
                move('S', 'L'); pair('S')
                if c != 'Z': r = {'A': 'R', 'B': 'B', 'C': 'C'}[c]; move(r, 'LT'); move('L', r)
    def at(k): name[k] = here()
    at('fetch'); unpair('W'); move('L', 'R'); unpair('W'); move('L', 'B'); dec('R', None, 'observe')
    at('select'); dec('R', None, 'compare'); letters('Z')
    at('entry'); letters('C*+')
    at('block'); inc('C'); letters(''.join(words)); dec('R', 'block', 'compare')
    at('compare'); letters('B*')
    at('cache'); dec('C', None, 'empty'); dec('T', 'cache', 'final')
    at('empty'); move('B', 'TT'); dec('T', 'cache', 'final')
    at('final'); move('B', 'T'); dec('C', 'select', 'observe')
    at('observe'); dec('C', None, 'clear'); dec('C', None, 'clear'); dec('C', 'clear', 'stop')
    at('clear'); move('C', ''); unpair('S'); move('L', 'C'); dec('S', None, 'reset'); inc('O'); move('O', 'S', 'fetch')
    at('reset'); move('T', '')
    at('again'); inc('T'); dec('C', None, 'done'); inc('W', 'again')
    at('done'); pair('S', 'fetch')
    at('stop')
    return [tuple(name.get(x, x) if i >= 2 else x for i, x in enumerate(op)) for op in code], name['entry']

def check(tm, words, addr):
    t, n = load(tm); file_check(t); k, _, w, regs = boot(t, n, addr); code, pc = program(words); end = len(code); M = Side(t, n)
    may = sum(1 << i for i, v in enumerate(regs) if v) | 1 << 7
    start = (127, 39, tuple(w), pc, may); todo, seen, sites, halts = deque([start]), {start}, set(), 0
    while todo:
        q, j, x, pc, may = todo.popleft()
        while pc != end and code[pc][0] == '-' and not may >> SLOTS.index(code[pc][1]) & 1: sites.add(pc); pc = code[pc][3]   # certainly zero
        r, y = M.request(q, j, x, may)
        if pc == end or r == 'halt': assert pc == end and r == 'halt', ('halt mismatch', pc, r); halts += 1; continue
        op = code[pc]; sites.add(pc); s = SLOTS.index(op[1]); assert r == (8 if op[0] == '+' else 17) + s, ('wrong request', pc, op, r)
        nxt = [(25, op[2], may | 1 << s)] if op[0] == '+' else [(25, op[2], may), (26, op[3], may & ~(1 << s))]
        for a, p, m in nxt:
            z = (a, 0, y, p, m)
            if z not in seen: seen.add(z); todo.append(z)
    assert halts and sites == set(range(end)), 'some instruction was never exercised'
    return n, k, regs, len(seen), end, M.longest

pair = lambda x, y: (x + y) * (x + y + 1) // 2 + y
def value(word, a, b, c):
    s = []
    for ch in word:
        if ch == '+': s[-1] += 1
        elif ch == '*': y = s.pop(); x = s.pop(); s.append(2 * pair(y, x))
        else: s.append({'A': a, 'B': b, 'C': c, 'Z': 0}[ch])
    assert len(s) == 1; return s[0]

def rearranged(new, old, regs):
    """Permitted: any order of all rows but the last; a<->b inside those rows; a<->c inside the last row."""
    ab, ac = str.maketrans('AB', 'BA'), str.maketrans('AC', 'CA')
    canon = lambda w: min(w, w.translate(ab))
    assert sorted(map(canon, new[:-1])) == sorted(map(canon, old[:-1])) and new[-1] in (old[-1], old[-1].translate(ac)) and 'C' in new[-1]
    R, C = regs[SLOTS.index('R')], regs[SLOTS.index('C')]
    vals = [value(w, a, 0, C + R + 1 - a) for a in range(R, -1, -1) for w in new]      # launch blocks
    header = 2 * pair(C, 0) + 1; seen = [v + 1 for v in vals[:-2] + [header]] + [6]     # values observed during launch
    assert 2 not in seen and vals[-1] >= C + R + 1 and vals[-2] != 2
    return len(vals), min(vals[:-2])

if __name__ == '__main__':
    words = open(sys.argv[2]).read().split(); n, k, regs, joint, sites, longest = check(sys.argv[1], words, int(sys.argv[3]))
    print(f'OK: {n} states run the {sites}-instruction register program for these {len(words)} rows; startup {k} steps, {joint} joint inputs, longest phase {longest}')
    if len(sys.argv) > 4: print('OK: permitted rearrangement; launch emits %d values, smallest observed row value %d' % rearranged(words, open(sys.argv[4]).read().split(), regs))
