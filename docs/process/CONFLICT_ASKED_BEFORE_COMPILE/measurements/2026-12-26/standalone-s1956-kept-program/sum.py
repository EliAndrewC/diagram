import json,sys,statistics as S
R=[json.loads(l) for f in sys.argv[1:] for l in open(f)]
for t in ('T68','T67'):
    for g in ('kept','unopt'):
        for cold in (False,True):
            r=[x for x in R if (x['tree'],x['gate'],x['cold'])==(t,g,cold)]
            if not r: continue
            v=sorted(x['total'] for x in r)
            print(t,g,'cold' if cold else 'warm','n',len(v),'min',v[0],'median',round(S.median(v),2),'max',v[-1],'over3',sum(a>3 for a in v),'over10',sum(a>10 for a in v),'cpu med',round(S.median(x['cpu'] for x in r),2),'load',round(min(x['load'] for x in r)),round(max(x['load'] for x in r)),'answers',{(x['rc'],x['said']) for x in r})
            names=list(dict.fromkeys(s[0] for x in r for s in x['steps']))
            for n in names:
                w=[s[1] for x in r for s in x['steps'] if s[0]==n]; print('    ',n,'median',round(S.median(w),2),'max',max(w))
            top=max(r,key=lambda x:x['total'])
            print('   slowest',top['when'],top['total'],top['psi'],'majflt',top['majflt'])
            for c in sorted(top['calls'],key=lambda c:-c['s'])[:4]: print('      ',c['at'],c['s'],c['argv'].split('/w1 ')[-1].split('/w2 ')[-1][-60:])
