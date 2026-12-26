import json, re, sys
for p in sys.argv[1:]:
    t = open(p).read()
    u = json.loads(re.search(r'const UNIT_DATA = (\[.*?\]);\n', t, re.S).group(1))
    ws = [x for x in u if x['name'].startswith('l7r_')]
    dep = [x for x in u if not x['name'].startswith('l7r_')]
    wall = max(x['start'] + x['duration'] for x in u)
    print(f"{p.split('/')[-2]}/{p.split('/')[-1]}: wall {wall:.0f}s, units {len(u)}, workspace {sum(x['duration'] for x in ws):.0f}s, deps {sum(x['duration'] for x in dep):.0f}s")
    for x in sorted(ws, key=lambda x: -x['duration']):
        print(f"   {x['duration']:7.1f}s {x['name']}{x['target']}")
