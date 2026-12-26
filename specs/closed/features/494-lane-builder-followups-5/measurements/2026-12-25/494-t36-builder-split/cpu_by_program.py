# CPU seconds by program over a window, from two reads of /proc (live processes, and those that ended and were reaped by one that lives).
# python3 cpu_by_program.py <seconds>
import os, sys, time
from collections import Counter
HZ = os.sysconf('SC_CLK_TCK')
def look():
    o = {}
    for p in filter(str.isdigit, os.listdir('/proc')):
        try: s = open(f'/proc/{p}/stat').read(); a = open(f'/proc/{p}/cmdline').read().split('\0')
        except OSError: continue
        n = s[s.index('(') + 1:s.rindex(')')]; f = s[s.rindex(')') + 2:].split()
        o[p, f[19]] = (n, (int(f[11]) + int(f[12])) / HZ, (int(f[13]) + int(f[14])) / HZ, int(f[16]))
    return o
def total(): return [int(x) / HZ for x in open('/proc/stat').readline().split()[1:9]]
secs = int(sys.argv[1]); a, ta, t = look(), total(), time.time(); seen = dict(a); first = dict(a)
while time.time() - t < secs:
    time.sleep(2)
    for k, v in look().items(): first.setdefault(k, (v[0], 0, 0, v[3])); seen[k] = v
tb, wall = total(), time.time() - t
c, nice = Counter(), {}
for k, v in seen.items():
    c[v[0]] += v[1] - first[k][1]; nice.setdefault(v[0], Counter())[v[3]] += v[1] - first[k][1]
d = [y - x for x, y in zip(ta, tb)]
print(f'{time.strftime("%FT%TZ", time.gmtime())}, {wall:.0f} s; machine: busy {(sum(d) - d[3] - d[4]) / wall:.1f} cores of {os.cpu_count()}, idle {d[3] / wall:.1f}, io wait {d[4] / wall:.1f}; seen here, processes that lived past a 2 s look: {sum(c.values()) / wall:.1f} cores')
for n, s in c.most_common(14): print(f'  {n:18} {s / wall:6.2f} cores   mostly nice {nice[n].most_common(1)[0][0]}')
