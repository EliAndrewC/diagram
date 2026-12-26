# misses by class with develop's own moves (reflog), builders' trees, all runs since the fill's code
import json,subprocess
import d
from d import *
rl=[l.split('|') for l in subprocess.run(['git','-C','/diagram','reflog','show','develop','--date=unix','--format=%H|%gd'],capture_output=True,text=True).stdout.split('\n') if l][::-1]
moves=[(h,int(g.split('{')[1][:-1])) for h,g in rl]; moves=[m for m in moves if m[1]>1766600000]
# when a commit came to develop: the first move whose tip contains it
order=subprocess.run(['git','-C','/diagram','rev-list','--first-parent','develop','--since=2026-12-24'],capture_output=True,text=True).stdout.split()[::-1]
ct={c:int(t) for c,t in (l.split() for l in subprocess.run(['git','-C','/diagram','log','--first-parent','develop','--since=2026-12-24','--format=%H %ct'],capture_output=True,text=True).stdout.split('\n') if l)}
pos={c:i for i,c in enumerate(order)}
mv=[(pos[h],t) for h,t in moves if h in pos]
def moved(cttime):
    # commits with committer time <= cttime, the last one's position
    i=max((pos[c] for c in order if ct[c]<=cttime),default=0)
    return min((t for p,t in mv if p>=i),default=9e12)
for m,x in dig.items():
    for g,v in x.items():
        if 'develop' in v: v['develop']=moved(v['develop'])
state={};tot=Counter();per={}
for r in sorted(rows,key=lambda r:r['t1']):
    s=short(r);st=state.setdefault(s,{})
    for x in r.get('units') or []:
        if x.get('content'):st[nz(x['crate'])]=x['content']
    if s=='check':continue
    for x in r.get('units') or []:
        if not x['kind'].startswith('lib') or not x.get('made',True):continue
        n=nz(x['crate']); t=iso(r['t0'])
        def cls(m):
            if not st.get(m): return 'develop'
            v=dig.get(m,{}).get(st[m])
            if v is None:return 'own'
            return 'develop' if v.get('develop',9e12)<=t else 'staging' if v.get('staging',9e12)<=t else 'own'
        cs=[cls(m) for m in (under(n)|{n} if n in deps else [])]
        k='outside' if n not in deps else 'own' if 'own' in cs else 'staging, not yet promoted' if 'staging' in cs else 'on develop'
        if r['t0'][11:]>='19:42':
            tot[(r['step'],k,bool(x.get('served')))]+=1
            if k in('on develop','outside') and not x.get('served'): per.setdefault((r['t0'][11:19],s,r.get('task'),r['step'],r['make'],r['crates'][0]),[]).append((n,str(x.get('unit'))[:5],x.get('why','')[:12]))
for k,v in sorted(tot.items()):print(v,k)
for k,v in per.items():print(k,len(v),v[:8])
