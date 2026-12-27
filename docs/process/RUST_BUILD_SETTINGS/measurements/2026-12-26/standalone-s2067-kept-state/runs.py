# Promotion's builds with the crates again.py lays to BACK, beside what the shared cache served each run.
# Run: python3 runs.py <common .git dir> <out.json of again.py>   (UTC). Reads only.
import json,glob,collections,sys
out=json.load(open(sys.argv[2]))
back=collections.defaultdict(list)
for x in out:
    if x[4].startswith('BACK') and 'check' in x[1]['clone']: back[x[1].get('run')].append(x)
rows={}
for f in glob.glob(sys.argv[1]+'/l7r-events/*.jsonl'):
    for l in open(f,errors='replace'):
        if '"Phase"' in l and 'worktrees/check' in l:
            r=json.loads(l); rows[(r['t0'],r['t1'],r['step'])]=r
S={};B=collections.defaultdict(list)
for r in sorted(rows.values(),key=lambda r:r['t0']):
    if r['step']=='shared-build': S.setdefault(r['run'],[]).append(r)
    elif isinstance(r.get('units'),list): B[r['run']].append(r)
tot=collections.Counter()
for run,bs in sorted(B.items(),key=lambda x:x[1][0]['t0']):
    t=bs[0]['t0']
    if t<'2026-12-25T23:01': continue
    us=[u for b in bs for u in b['units'] if u.get('secs') is not None]
    lib=[u for u in us if u['kind'].startswith('lib')]; test=[u for u in us if u['kind'].startswith('test')]
    s=S.get(run); h=sum(x['hits'] for x in s) if s else None; m=sum(x['misses'] for x in s) if s else None
    bk=back.get(run,[]); bl=[x for x in bk if x[2]['kind'].startswith('lib')]
    p='1 <17:07' if t<'2026-12-26T17:07' else '2 <21:47' if t<'2026-12-26T21:47' else '3 after'
    ml=sum(x[0] for x in bl)/60; mt=(sum(x[0] for x in bk)/60)-ml
    tot[p,'lib units']+=len(lib);tot[p,'backlib']+=len(bl);tot[p,'backlib min']+=ml;tot[p,'backtest min']+=mt;tot[p,'hits']+=h or 0;tot[p,'miss']+=m or 0
    if bk: print(t[5:16],'lib',len(lib),'served',sum(bool(u.get('served')) for u in lib),'test',len(test),'other',len(us)-len(lib)-len(test),'| hits',h,'miss',m,'| BACK lib',len(bl),round(ml,1),'test',len(bk)-len(bl),round(mt,1), bs[0]['make'] if 'make' in bs[0] else '', 'codes',{b['code'] for b in bs})
for k,v in sorted(tot.items()): print(k,round(v,1))
