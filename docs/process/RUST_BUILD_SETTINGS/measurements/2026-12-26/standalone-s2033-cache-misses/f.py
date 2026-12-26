import json,datetime,collections,glob
iso=lambda s:datetime.datetime.fromisoformat(s.replace('Z','+00:00')).timestamp()
H=lambda t:datetime.datetime.fromtimestamp(t,datetime.timezone.utc).isoformat()[:13]
F=[tuple(map(float,l.split())) for l in open('files')]
print('files',len(F),'GB',sum(f[2] for f in F)/1e9,'touched after birth',sum(f[1]-f[0]>2 for f in F))
now=max(f[1] for f in F)
print('oldest last use h ago',(now-sorted(f[1] for f in F)[1])/3600,'oldest birth',(now-sorted(f[0] for f in F)[1])/3600)
sb=[]
for p in glob.glob('/diagram/.git/l7r-events/*.jsonl'):
    for l in open(p,errors='replace'):
        if '"shared-build"' in l:
            try:r=json.loads(l)
            except:continue
            if r.get('step')=='shared-build':sb.append(r)
for lo,hi in (('17:10','19:42'),('19:42','20:33'),('17:10','20:33')):
    a,b=iso(f'2026-12-26T{lo}:00Z'),iso(f'2026-12-26T{hi}:00Z')
    print(lo,hi,'misses, runs wholly inside',sum(r['misses'] for r in sb if a<=iso(r['t0'])and iso(r['t1'])<=b),'overlapping',sum(r['misses'] for r in sb if a<iso(r['t1'])and iso(r['t0'])<b),'files born inside, still there',sum(a<=f[0]<=b for f in F))
h=collections.Counter();n=collections.Counter();b=collections.Counter()
for r in sb:h[r['t1'][:13]]+=r['misses']
for f in F:n[H(f[0])]+=1;b[H(f[0])]+=f[2]/1e6
for k in sorted(set(h)|set(n)):print(k,'misses',h[k],'born',n[k],'MB',round(b[k]))
