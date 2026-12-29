import re,glob,collections as C
src=open(__file__.rsplit('/',1)[0]+'/repairs.py').read().split('reps={')[0]
exec(src)
cost=lambda t:t.get('fresh',0)+2*t.get('cache_write',0)+.05*t.get('cache_read',0)+5*t.get('output',0)
last={}
for d in J(G+'l7r-events/usage/usage.jsonl'):
    if d.get('tasks') and isinstance(d.get('tokens'),dict) and d['utc']>=S:last[(d['feature'],tuple(d['tasks']),d.get('after'),d['utc'])]=d
price=C.Counter()
for d in last.values():
    for x in d['tasks']:price[x]+=cost(d['tokens'])/len(d['tasks'])
com={}
for d in J(G+'builder-pool.log'):
    if d.get('event')=='done' and d.get('commit') and not d.get('repair_of'):
        for x in re.findall(r'S\d+',str(d.get('detail'))):com[x]=d['commit']
n=C.Counter();t=C.Counter()
for p in sorted(glob.glob('/diagram/.worktrees/coordinator/specs/*/standalone-tasks/S*.md')):
    h=open(p).read().split('\n---\n')[0];i=re.search(r'^id: (\S+)',h,re.M)[1]
    ti=(re.search(r'^title: (.*)',h,re.M) or ['',''])[1]
    ag='\nagain: ' in h
    ti2=re.sub(r'^\(.*?\) *(\[.*?\] *)*','',ti)
    m=re.match(r'(the |a |one |two |three |\d+ |some )?([\w-]+ )?(flow )?tests? ',ti2[:200],re.I) and re.search(r'\b(fail\w*|red|flak\w*|dies|died|chance)\b',ti2[:250])
    if not(ag or m):continue
    k='again' if ag else 'title'
    K=C.Counter()
    if i in com:
        for f,v in lines_of(com[i]).items():
            if not f.startswith('specs/') and not f.endswith('refs.json'):K[kind(f)]+=sum(v.values())
    print(k,i,f'{price[i]/1e3:.0f}k',dict(K),ti2[:130]);
    if price[i]:n[k]+=1;t[k]+=price[i]
print(n,t)
