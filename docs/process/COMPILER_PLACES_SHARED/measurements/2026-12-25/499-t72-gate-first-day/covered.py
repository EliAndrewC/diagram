import json,statistics as st,collections,subprocess,re,os
R=json.load(open('/tmp/499-t72-logs/rows.json'))
print(json.dumps([d for d in R if d['step']=='slot-wait' and d['t0']>'2026-12-21T04'][:2]))
print(json.dumps([d for d in R if d['step']=='build' and d['t0']>'2026-12-21T04'][:1])[:700])
W=[d for d in R if d['step']=='slot-wait']
print(collections.Counter((d['t0'][:10],d.get('name') or d.get('of') or '-') for d in W).most_common(30))
cache={}
def anc(h):
    if h not in cache: cache[h]=subprocess.run(['git','merge-base','--is-ancestor','b1c93e0f38',h]).returncode==0
    return cache[h]
def head(tree,t):
    p='/diagram/.git/worktrees/%s/logs/HEAD'%tree
    if not os.path.exists(p): return None
    h=None
    for l in open(p,errors='replace'):
        m=re.match(r'\S+ (\S+) .*> (\d+) ',l)
        if m and int(m[2])<=t: h=m[1]
    return h
B=[d for d in R if d['step']=='tool-build' and '/.worktrees/b' in d['clone'] and d['name']=='l7r-gate' and '2026-12-21T02:03:12'<=d['t0']<'2026-12-22T02:03:12']
c=collections.Counter()
for d in B:
    h=head(d['clone'].split('/')[-1],d['a']); k='nohead' if not h else anc(h)
    c[k]+=1; w=[x for x in W if x['clone']==d['clone'] and -1<=d['a']-x['b']<=5]
    print(d['t0'][:19],d['clone'][-3:],d['make'],k,round(d['b']-d['a']),'wait',round(w[-1]['b']-w[-1]['a']) if w else None,'lent',d.get('tokens_lent'),'n',len(d.get('rebuilt') or []),d['code'])
print(c)
