"""Negative controls: change one transition of NEW at a time and check that verify.py notices."""
import sys, random, subprocess, os
from concurrent.futures import ThreadPoolExecutor
old, new, addr, count = sys.argv[1], sys.argv[2], sys.argv[3], int(sys.argv[4])
L = open(new).read().splitlines(); n = len(L) // 2; r = random.Random(5); jobs = []
for k in range(count):
    i = r.randrange(len(L)); f = L[i].split(); j = r.choice([2, 3, 4])
    f[j] = {2: str(1 - int(f[2])), 3: 'L' if f[3] == 'R' else 'R', 4: str(r.choice([x for x in range(n) if x != int(f[4])]))}[j]
    p = f'out/mut{k}.tm'; open(p, 'w', newline='\n').write('\n'.join(L[:i] + [' '.join(f)] + L[i + 1:]) + '\n'); jobs.append((p, L[i], ' '.join(f)))
def go(x):
    try: return x, subprocess.run([sys.executable, '-I', 'verify.py', old, x[0], addr], capture_output=True, timeout=100).returncode
    except subprocess.TimeoutExpired: return x, 'timeout'
with ThreadPoolExecutor(5) as ex: res = list(ex.map(go, jobs))
print('rejected', sum(c not in (0, 'timeout') for _, c in res), 'timeout', sum(c == 'timeout' for _, c in res), 'of', count)
for x, c in res:
    if c == 0: print('accepted:', x[1], '->', x[2])
