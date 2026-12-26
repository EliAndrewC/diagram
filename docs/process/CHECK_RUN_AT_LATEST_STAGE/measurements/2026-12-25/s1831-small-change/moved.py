# for each builder-checks red "moved while the checks ran": the paths, and minutes until the next builder-checks green
import json,re,glob,os,collections
from datetime import datetime as D
f=lambda s:D.fromisoformat(s.replace('Z','+00:00')).timestamp()
S=f('2026-12-25T05:00:00Z'); rows=[]
for p in glob.glob('/home/agent/.claude/projects/-diagram--worktrees-*/*.jsonl'):
    if os.path.getmtime(p)<S: continue
    calls={};open_=None
    for l in open(p):
        if '"timestamp"' not in l: continue
        d=json.loads(l)
        if d.get('type') not in('user','assistant') or f(d['timestamp'])<S: continue
        c=d['message']['content']; c=c if isinstance(c,list) else []
        for b in c:
            if b['type']=='tool_use': calls[b['id']]=json.dumps(b['input'])
            if b['type']=='tool_result':
                s=b.get('content'); s=s if isinstance(s,str) else ''.join(x.get('text','') for x in (s or []))
                i=calls.get(b['tool_use_id'],'');t=f(d['timestamp'])
                if 'make builder-checks' not in i: continue
                m=re.search(r'(?:hand-in )?has no green to confirm - run them again:\n(.*?)(?:make: |$)',s,re.S)
                if m:
                    ps=[x.strip() for x in m.group(1).split('\n') if x.strip()]
                    open_=(p.split('worktrees-')[1][:8],d['timestamp'][5:16],t,ps); rows.append([open_,None]); continue
                if open_ and rows[-1][1] is None and 'make: *' not in s and 'its check goes on' not in s and 'running in the background' not in s: rows[-1][1]=t-open_[2]
k=collections.defaultdict(list)
for (tree,ts,_,ps),dt in rows:
    c='none shown' if not ps else 'docs/specs only' if all(re.match(r'(specs|docs)/',x) for x in ps) else 'code or other'
    k[c].append(dt/60 if dt else None)
for c,v in k.items():
    g=sorted(x for x in v if x is not None); print(c,len(v),'closed',len(g),'min to next green: median',round(g[len(g)//2],1),'sum',round(sum(g)),'max',round(g[-1],1))
print([r[0][3] for r in rows if r[0][3] and not all(re.match(r'(specs|docs)/',x) for x in r[0][3])][:8])
