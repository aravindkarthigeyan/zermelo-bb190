"""Build word list and transition table from a layout.  usage: python -I build.py WORDS LAYOUT OUTPREFIX [BASE.tm]
The 93 controller states are copied from a published table of the same family (default input/Z191.tm)."""
import sys
def build(words, layout, base):
    f = open(layout).read().split(); rows = open(words).read().split(); n0 = len(rows)
    out = []
    for item in filter(None, f[0].split(',')):
        i, v = map(int, item.split('.')); w = rows[i]
        if v: w = w.translate(str.maketrans('AC', 'CA') if i == n0 - 1 else str.maketrans('AB', 'BA'))
        out.append((i, v, w))
    assert sorted(i for i, _, _ in out) == list(range(n0)) and out[-1][0] == n0 - 1
    assert f[1].replace('(', '').replace(')', '') == ''.join(w for _, _, w in out)
    shared = int(f[6][7:]) if f[6].startswith('shared:') else None   # decoder state shared with the comparator
    cost, entry, head, reset, _, *w = map(int, f[2:6] + ['-1'] + f[7:]); assert (f[6] == '-1' or shared is not None) and cost == len(w) // 2 + (shared is None)
    n = 93 + cost
    reuse = sorted(set(range(70, 111)) - {75, 76, 92, 93}); lab = [69, 69, 61, 60, 62, 52] + reuse + list(range(130, n))
    b = [l.split() for l in open(base)]; nb = len(b) // 2; t = {}
    for l in b:
        q, s = int(l[0]), int(l[1])
        if q < 130 and q not in reuse: t[q, s] = [int(l[2]), l[3], n if int(l[4]) == nb else int(l[4])]
    for k, x in enumerate(w):
        q, s = lab[6 + k // 2], k % 2
        assert not (s and abs(x) in (0, 5)) and not (not s and abs(x) in (1, 2)), 'illegal leaf side'
        t[q, s] = [s, 'R' if x < 0 else 'L', lab[abs(x)]]
    last = lab[-1]
    t[117, 0] = [0, 'L', lab[entry]]; t[63, 1] = [1, 'L', lab[head]]; t[61, 1] = [1, 'R', lab[reset]]
    if shared is None: t[40, 0] = [0, 'L', last]; t[last, 0] = [0, 'L', 120]; t[last, 1] = [1, 'L', 69]; t[120, 1] = [1, 'L', 62]
    else: t[40, 0] = [0, 'L', 120]; t[120, 1] = [1, 'R', lab[shared]]
    assert set(t) == {(q, s) for q in range(n) for s in (0, 1)}
    return out, ''.join(f'{q} {s} {t[q, s][0]} {t[q, s][1]} {t[q, s][2]}\n' for q in range(n) for s in (0, 1)), n
if __name__ == '__main__':
    out, tm, n = build(*sys.argv[1:3], sys.argv[4] if len(sys.argv) > 4 else 'input/Z191.tm')
    p = sys.argv[3]
    open(p + '.tm', 'w', newline='\n').write(tm); open(p + '.word', 'w', newline='\n').write(''.join(w + '\n' for _, _, w in out))
    print(n, 'states; rows', [(i + 1, 'swapped' if v else '') for i, v, _ in out])
