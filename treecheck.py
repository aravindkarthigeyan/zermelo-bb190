"""Walk a layout's wires along every leaf of its tree (with true entry history) and compare the leaf reached."""
import sys
def check(path, verbose=True):
    f = open(path).read().split(); entry, head = int(f[3]), int(f[4]); w = list(map(int, f[7:])); s = f[1]; bad = []
    def parse(i):
        if s[i] == '(':
            a, i = parse(i + 1); b, i = parse(i); return (a, b), i + 1
        return s[i], i + 1
    tree = parse(0)[0]
    def go(t, q, tape, n):           # tape: bits oldest first
        if isinstance(t, str):
            if 'ABCZ*+'[q] != t if q < 6 else True: bad.append((''.join(map(str, tape)), t, q))
            return n + 1
        for b, c in ((1, t[0]), (0, t[1])):
            x = tape + [b]; p = len(tape); r = q; k = 0
            while p < len(x) and k < 60 and r >= 6 and p >= 0:
                e = w[2 * (r - 6) + x[p]]; p += -1 if e < 0 else 1; r = abs(e); k += 1
            if p != len(x): bad.append((''.join(map(str, x)), 'stuck', r)); continue
            n = go(c, r, x, n)
        return n
    n = go(tree, entry, [0, 0, 1, 0, 1, 0, 0, 1, 0], 0) + go(('Z', ('C', ('*', '+'))), head, [1, 1, 0, 0, 1, 0, 1, 0, 1], 0)
    if verbose: print(path, 'leaves', n, 'wrong', len(bad), bad[:4])
    return not bad
if __name__ == '__main__': sys.exit(not all([check(p) for p in sys.argv[1:]]))
