from cls import *
small=[r for r in rows if r[0]>=15 and 0<size.get(r[1],0)<=10]
# a turn's phase: the opening to the first edit or check, the work to the first `make decide`, the paper to the first hand-in, the end
for nm,rs in(('small',small),('all',[r for r in rows if r[0]>=15])):
    c=collections.Counter()
    for r in rs:
        ks=[{kind(a,b) for a,b,_ in r[3][i]} for i,_ in r[4]]
        def first(f,a=0):return next((k for k in range(a,len(ks)) if ks[k]&f),len(ks))
        e=first({'edit','checks','write'}); d=first({'decide'},e); h=max([k for k in range(len(ks)) if 'handin' in ks[k]] or [len(ks)])
        c['reading before the first edit or check']+=e;c['work to the first make decide']+=d-e;c['first make decide to the last hand-in']+=max(0,h-d);c['after it']+=len(ks)-max(h,d)
    print(nm,len(rs),{k:round(v/len(rs),1) for k,v in c.items()},round(sum(r[0] for r in rs)/len(rs),1))
