import json,glob,statistics as st,collections
S=sorted((json.loads(l) for f in glob.glob('/diagram/.git/l7r-events/samples/mem-samples*.jsonl') for l in open(f)),key=lambda d:d['utc'])
W=[('lowered 12-22','2026-12-22T00:45:53Z','2026-12-22T03:09:24Z'),('lowered 12-27','2026-12-27T23:46:33Z','2026-12-28T01:06:22Z'),('10 GiB before','2026-12-21T20:00:00Z','2026-12-21T23:18:15Z')]
for n,a,b in W:
    w=[d for d in S if a<=d['utc']<b]
    print('\n',n,len(w),'held median',st.median(len(d['held']) for d in w),'over 5 GiB',sum(d['mem_use']['used']>5*2**30 for d in w),'max GiB',round(max(d['mem_use']['used'] for d in w)/2**30,2),'oom_kill',w[0].get('oom_kill'),w[-1].get('oom_kill'))
    for lo,hi in((0,0),(1,4),(5,8),(9,99)):
        g=[d for d in w if lo<=(d.get('rustc')or 0)<=hi]
        if g:print('  rustc %d-%d: %d samples, GiB median %.2f, max %.2f, over 5 GiB %d'%(lo,hi,len(g),st.median(d['mem_use']['used'] for d in g)/2**30,max(d['mem_use']['used'] for d in g)/2**30,sum(d['mem_use']['used']>5*2**30 for d in g)))
    print('  rustc by quarter hour',[max((d.get('rustc')or 0) for d in w[i:i+80]) for i in range(0,len(w),80)])
