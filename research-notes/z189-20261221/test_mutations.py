"""Deliberate faults for verify.py.  Run:  python -B -I -S test_mutations.py
Every fault is applied below the file digests. Table faults skip the layout comparison, so the checks of the
literal transitions have to find them."""
import sys, random; sys.path.insert(0, '.')
import verify as V
NAME = 'Z189'
layout, table, word = (V.text(f'{NAME}.{e}') for e in ('layout', 'tm', 'word'))
words = word.split(); f = layout.split(); good = table.splitlines()
def direct(lines):
    t, n = V.parse('\n'.join(lines) + '\n'); V.local(t); window, _, _ = V.boot(t, n); V.simulate(t, n, words, window)
def rejected(run):
    try: run()
    except (AssertionError, KeyError, IndexError, ValueError): return True
    return False
def field(i, x): return ' '.join(f[:i] + [str(x)] + f[i + 1:])
def layout_fault(text): return lambda: V.replay(text, table, word)
named = {
    'main entry moved': layout_fault(field(3, int(f[3]) + 1)),
    'header entry moved': layout_fault(field(4, int(f[4]) + 1)),
    'reset entry moved': layout_fault(field(5, int(f[5]) + 1)),
    'decoder count changed': layout_fault(field(2, int(f[2]) + 1)),
    'one wire reversed': layout_fault(field(20, -int(f[20]))),
    'two rules exchanged': lambda: V.replay(layout, table, ' '.join([words[1], words[0]] + words[2:])),
    'variables of the last rule exchanged': lambda: V.replay(layout, table, ' '.join(words[:-1] + [words[-1].translate(str.maketrans('AB', 'BA'))])),
    'one plus deleted': lambda: V.replay(layout, table, word.replace('+', '', 1)),
    'second halt edge': lambda: direct([l if i != 89 else ' '.join(l.split()[:4] + [good[88].split()[4]]) for i, l in enumerate(good)]),
}
def table_fault(seed):
    r = random.Random(seed); i = r.randrange(len(good)); g = good[i].split(); k = 2 + seed % 3; n = len(good) // 2
    g[k] = str(1 - int(g[k])) if k == 2 else 'LR'[g[k] == 'L'] if k == 3 else str(r.choice([u for u in range(n) if str(u) != g[k]]))
    return f'{good[i]} -> {" ".join(g)}', lambda: direct(good[:i] + [' '.join(g)] + good[i + 1:])
if __name__ == '__main__':
    direct(good); bad = [k for k, run in named.items() if not rejected(run)]
    for seed in range(60):
        k, run = table_fault(seed)
        if not rejected(run): bad.append(k)
    print(f'{len(named)} named faults and 60 single-transition faults; accepted: {bad or "none"}')
    assert not bad
