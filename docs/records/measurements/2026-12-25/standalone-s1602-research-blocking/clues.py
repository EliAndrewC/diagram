import json,glob,collections
s={};rp=collections.Counter();rb=collections.Counter()
for p in glob.glob('/diagram/.git/l7r-events/**/*.jsonl',recursive=True):
    for l in open(p,errors='replace'):
        if '"page-session"' in l and '"Phase"' in l:
            e=json.loads(l)
            if e.get('ev')=='Phase' and e.get('src')=='page-session': s[(e['t0'],e['t1'],e.get('name'))]=e
        elif '"research-pass"' in l and '"PreToolUse"' in l:
            e=json.loads(l)
            if e.get('ev')=='PreToolUse' and e.get('agent')=='research-pass':
                rp[e['t'][:10]]+=1; rb[e['t'][:10]]+=bool(e.get('blocks'))
t=collections.defaultdict(lambda:[0,0])
for e in s.values(): t[e['t0'][:10]][0]+=1; t[e['t0'][:10]][1]+=bool(e.get('blocks'))
print('page phases (n, with a Blocks clue):',{k:t[k] for k in sorted(t)}); print('clues:',[(e['t0'][:16],e['blocks'],e.get('step')) for e in s.values() if e.get('blocks')][:12])
print('research-pass dispatches (n, with clue):',{k:(rp[k],rb[k]) for k in sorted(rp) if k>='2026-11-15'})
