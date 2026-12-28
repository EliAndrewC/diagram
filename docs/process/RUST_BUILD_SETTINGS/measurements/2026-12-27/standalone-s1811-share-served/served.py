# The compiler cache's share served to tasks' builds, and what promotion's fill took (S1811).
# python3 served.py <events dir> <from> <to>: reads each Phase line of steps shared-build and shared-fill that ended in the window.
import collections, datetime, glob, json, re, statistics as st, sys
ev, a, b = sys.argv[1], sys.argv[2].rstrip('Z'), sys.argv[3].rstrip('Z')
def when(s): return datetime.datetime.fromisoformat(s.replace('Z', '+00:00'))
seen, builds, fills = set(), [], []
for f in sorted(glob.glob(ev + '/*.jsonl')):
    for line in open(f, errors='replace'):
        if '"shared-build"' not in line and '"shared-fill"' not in line: continue
        try: d = json.loads(line)
        except ValueError: continue
        if d.get('ev') != 'Phase' or not a <= d.get('t1', '') < b: continue
        key = (d['step'], d['t0'], d['t1'], d.get('run'), d.get('clone'))
        if key in seen: continue
        seen.add(key)
        d['s'] = (when(d['t1']) - when(d['t0'])).total_seconds()
        (builds if d['step'] == 'shared-build' else fills).append(d)
def share(ls):
    h, m = sum(d.get('hits', 0) for d in ls), sum(d.get('misses', 0) for d in ls)
    return f'{len(ls)} lines, {sum(1 for d in ls if d.get("hits",0)+d.get("misses",0))} that asked, hits {h}, misses {m}, served {100*h/max(1,h+m):.1f}%, {sum(d["s"] for d in ls)/60:.0f} min'
def tree(d): return d.get('clone', '?').rsplit('/', 1)[-1]
promo = [d for d in builds if d.get('make') == 'check-tier' or tree(d) == 'check']
tasks = [d for d in builds if d not in promo]
print('window', a, b)
print('tasks:    ', share(tasks))
print('promotion:', share(promo))
for name, k in (('make', lambda d: d.get('make')), ('tree', tree), ('6 hours from', lambda d: str(int((when(d['t1'])-when(a + 'Z')).total_seconds()//21600)*6)+'h')):
    g = collections.defaultdict(list)
    for d in tasks: g[k(d)].append(d)
    print('by', name)
    for n, ls in sorted(g.items(), key=lambda x: str(x[0])): print('  ', n, share(ls))
asked = [d for d in tasks if d.get('hits', 0) + d.get('misses', 0)]
asked.sort(key=lambda d: -(d['hits'] + d['misses']))
print('without the 5 largest:', share(asked[5:]))
print('largest misses:', [(tree(d), d['t1'][5:16], d['hits'], d['misses']) for d in sorted(asked, key=lambda d: -d['misses'])[:8]])
s = sorted(d['s'] for d in fills)
if s:
    print(f'fills: {len(s)}, {sum(s)/60:.0f} min, median {st.median(s):.0f} s, slowest tenth from {s[int(.9*len(s))]:.0f} s, longest {s[-1]:.0f} s')
    print('standing/libraries:', sum(d['standing'] for d in fills), sum(d['libraries'] for d in fills), 'fills not whole:', [(d['t1'][5:16], d['standing'], d['libraries']) for d in fills if d['standing'] < d['libraries']][:20])
    print('asked again:', sum(d.get('asked', 0) for d in fills))
