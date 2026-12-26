import json, re, sys
p = sys.argv[1]
t = open(p).read()
m = re.search(r'const UNIT_DATA = (\[.*?\]);\n', t, re.S)
u = json.loads(m.group(1))
tot = max(x['start'] + x['duration'] for x in u)
print(f'units {len(u)}  wall {tot:.1f}s  sum of unit time {sum(x["duration"] for x in u):.1f}s')
for x in sorted(u, key=lambda x: -x['duration'])[:int(sys.argv[2]) if len(sys.argv) > 2 else 10]:
    print(f'{x["duration"]:7.1f}s  start {x["start"]:6.1f}  {x["name"]} {x.get("target","").strip()} {x.get("mode","")}  rmeta {x.get("rmeta_time")}')
# critical path: walk back from the last-ending unit through the unlocked_by chain
by = {x['i']: x for x in u}
unlock = {}
for x in u:
    for j in x.get('unlocked_units', []) + x.get('unlocked_rmeta_units', []):
        unlock.setdefault(j, []).append(x['i'])
cur = max(u, key=lambda x: x['start'] + x['duration'])
chain = []
while cur:
    chain.append(cur)
    ps = unlock.get(cur['i'], [])
    cur = max((by[q] for q in ps), key=lambda y: y['start'] + y['duration'], default=None)
print('critical path (last unit back):')
for x in chain:
    print(f'  {x["start"]:6.1f}-{x["start"]+x["duration"]:6.1f}  {x["duration"]:6.1f}s  {x["name"]} {x.get("target","").strip()}')
