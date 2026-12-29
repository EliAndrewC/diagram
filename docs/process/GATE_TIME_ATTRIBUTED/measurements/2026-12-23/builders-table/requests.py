# requests.py: compiles.csv's rows grouped into requests: rows of one task, one asking command, each starting within 20 s of the last one's end (no-op rows bridge)
import csv,collections
R=[r for r in csv.DictReader(open('compiles.csv')) if r['task']]
sec=lambda s:sum(int(x)*m for x,m in zip(s.split(':'),(3600,60,1)))
f=lambda v:float(v) if v not in ('',None) else 0
T=collections.defaultdict(list)
for r in R: T[r['task']].append(r)
tot=[0]*6
print('task requests runs crates compile_wait_min first_wait_min later_waits_min tooWide')
big=[]
for t,rs in T.items():
    rs.sort(key=lambda r:sec(r['start_utc'])); G=[]; end=-1e9; who=None
    for r in rs:
        s=sec(r['start_utc']); a=r['asked_by'].split()[0]
        if a!=who or s-end>20: G.append([])
        G[-1].append(r); end=max(end if a==who else -1e9,s+f(r['seconds'])); who=a
    G=[[r for r in g if not r['verdict'].startswith('no-op')] for g in G]; G=[g for g in G if g]
    runs=sum(map(len,G)); cr=sum(f(r['crates_compiled']) for g in G for r in g)
    w=sum(f(r['wait_s']) for g in G for r in g)/60
    first=sum(next((f(r['wait_s']) for r in g if f(r['wait_s'])>0),0) for g in G)/60
    if runs:
        print(t,len(G),runs,int(cr),round(w,1),round(first,1),round(w-first,1))
        for i,v in enumerate((len(G),runs,cr,w,first,w-first)): tot[i]+=v
        for g in G: big.append((len(g),t,g[0]['start_utc'],g[0]['asked_by'][:22],round(sum(f(r['seconds']) for r in g)/60,1),round(sum(f(r['wait_s']) for r in g)/60,1)))
print('ALL',[round(x,1) for x in tot]); print(*sorted(big,reverse=True)[:12],sep='\n')
