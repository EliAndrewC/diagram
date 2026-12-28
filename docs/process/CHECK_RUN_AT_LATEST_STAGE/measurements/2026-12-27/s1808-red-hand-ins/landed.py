# Each landed hand-in, by whether it went on after a stop and how the last check since that stop ended; reads what steps.py wrote.
import json,collections,subprocess,re
D=json.load(open('/tmp/standalone-s1808-ev.json'))
log=subprocess.run(['git','-C','/diagram/.worktrees/b6','log','staging','--since=2026-12-23T10:00','--format=%H%x09%ct%x09%P%x09%s'],capture_output=True,text=True).stdout.splitlines()
import datetime
def ts(s): return datetime.datetime.fromisoformat(s.replace('Z','+00:00')).timestamp()
G=[l.split('\t',3) for l in log]
C=collections.Counter(); out=[]
for clone,ev in D.items():
    ev.sort(); runs=collections.OrderedDict()
    for t0,t,m,src,step,code,run,feat,task in ev:
        r=runs.setdefault(('d' if 'builder-done' in m else 'c',run),dict(k='d' if 'builder-done' in m else 'c',t0=t0,t=t,s=[],feat=feat,task=task)); r['s'].append((src,step,code)); r['t']=max(r['t'],t)
    L=list(runs.values())
    for i,r in enumerate(L):
        if r['k']!='d': continue
        if not any(b=='swap' and c==0 for a,b,c in r['s']) or not any(b=='end' and c==0 for a,b,c in r['s']): continue
        res=any(b=='resume' for a,b,c in r['s'])
        j=i-1; ch=[]
        while j>=0 and not L[j]['k']=='d': ch.append(L[j]); j-=1
        last=ch[0] if ch else None
        st='fresh' if not res else 'none' if not last else 'quickred' if any(a=='check' and c==1 for a,b,c in last['s']) else 'testred' if any(a=='rust' and b.split(':')[0] in('test','build') and c==101 for a,b,c in last['s']) else 'green'
        C[st]+=1
        c=[g for g in G if ts(r['t0'])-5<=float(g[1])<=ts(r['t'])+5 and r['task'] and re.search(r'\b'+re.escape(str(r['task']).split(',')[0].split()[0])+r'\b',g[3])]
        out.append(dict(st=st,t=r['t0'][:19],clone=clone.split('/')[-1],feat=r['feat'],task=r['task'],sha=c[0][0] if c else None,parent=c[0][2] if c else None))
print(C, collections.Counter((o['st'],bool(o['sha'])) for o in out)); json.dump(out,open('/tmp/standalone-s1808-land.json','w'))
print(min(o['t'] for o in out),max(o['t'] for o in out))
for o in out:
    if o['st']=='testred': print(o)
