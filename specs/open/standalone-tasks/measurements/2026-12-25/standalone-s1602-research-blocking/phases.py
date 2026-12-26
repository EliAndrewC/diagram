import json,glob,collections,datetime as D
f=lambda s:D.datetime.fromisoformat(s.replace('Z','+00:00')).timestamp()
seen={};
for p in glob.glob('/diagram/.git/l7r-events/**/*.jsonl',recursive=True):
    for l in open(p,errors='replace'):
        if '"page-session"' in l and '"Phase"' in l:
            e=json.loads(l)
            if e.get('ev')=='Phase' and e.get('src')=='page-session': seen[(e['t0'],e['t1'],e.get('name'))]=e
for d in ['2026-11-23','2026-11-24','2026-12-23','2026-12-24']:
    a=f(d+'T00:00:00Z');b=a+86400;tot=0;ed=[];n=c=0;cl=collections.Counter();durs=[]
    for e in seen.values():
        x,y=max(a,f(e['t0'])),min(b,f(e['t1']))
        if y>x:
            n+=1;tot+=y-x;ed+=[(x,1),(y,-1)];c+=bool(e.get('blocks'));cl[(e.get('clone','').split('/')[-1],e.get('blocks',''))]+=1;durs.append((y-x)/60)
    ed.sort();cur=mx=0;un=0;last=None
    for t,s in ed:
        if cur: un+=t-last
        cur+=s;mx=max(mx,cur);last=t
    durs.sort()
    print(d,'phases',n,'min',round(tot/60),'union min',round(un/60),'max at once',mx,'with clue',c,'median',round(durs[len(durs)//2],1),'max',round(durs[-1],1),dict(cl))
