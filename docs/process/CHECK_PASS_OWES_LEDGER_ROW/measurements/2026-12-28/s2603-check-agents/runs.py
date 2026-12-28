import json,os,glob,re,collections
P={'claude-sonnet-5-5':(2,2.5,4,.1,10),'claude-haiku-5-5':(.1,.125,.2,.01,.5)}
base=(4,5,8,.2,20)
head=collections.Counter()
tot=collections.defaultdict(lambda:[0,0.0,'0','9'])
for m in glob.glob(os.path.expanduser('~/.claude/projects/**/agent-*.meta.json'),recursive=True):
    try:t=json.load(open(m)).get('agentType','?')
    except OSError:continue
    j=m[:-10]+'.jsonl'
    if not os.path.exists(j):continue
    seen={};first='9';last='0'
    for l in open(j,errors='replace'):
        try:d=json.loads(l)
        except:continue
        ts=d.get('timestamp','')
        if ts: first=min(first,ts);last=max(last,ts)
        msg=d.get('message') or {}
        u=msg.get('usage') if isinstance(msg,dict) else None
        if u:seen[msg.get('id')]=(u,msg.get('model',''))
    pr=0
    for u,mod in seen.values():
        p=next((v for k,v in P.items() if mod.startswith(k)),base)
        cc=u.get('cache_creation') or {}
        h=cc.get('ephemeral_1h_input_tokens',0);w=u.get('cache_creation_input_tokens',0)-h
        pr+=(u.get('input_tokens',0)*p[0]+w*p[1]+h*p[2]+u.get('cache_read_input_tokens',0)*p[3]+u.get('output_tokens',0)*p[4])/4
    r=tot[t];r[0]+=1;r[1]+=pr;r[2]=max(r[2],last[:10]);r[3]=min(r[3],first[:10])
# headless top-level sessions
for j in glob.glob(os.path.expanduser('~/.claude/projects/*/*.jsonl')):
    t=None;seen={};last='0';first='9'
    if not os.path.exists(j):continue
    with open(j,errors='replace') as fh:
        for i,l in enumerate(fh):
            if t is None:
                if i>15: break
                if '"agentSetting"' in l:
                    t=json.loads(l).get('agentSetting')
                continue
            if '"usage"' not in l and first!='9': continue
            try:d=json.loads(l)
            except:continue
            ts=d.get('timestamp','')
            if ts: first=min(first,ts);last=max(last,ts)
            m=d.get('message') or {}
            if isinstance(m,dict) and m.get('usage'):seen[m.get('id')]=(m['usage'],m.get('model',''))
    if t is None:continue
    pr=0
    for u,mod in seen.values():
        p=next((v for k,v in P.items() if mod.startswith(k)),base)
        cc=u.get('cache_creation') or {}
        h=cc.get('ephemeral_1h_input_tokens',0);w=u.get('cache_creation_input_tokens',0)-h
        pr+=(u.get('input_tokens',0)*p[0]+w*p[1]+h*p[2]+u.get('cache_read_input_tokens',0)*p[3]+u.get('output_tokens',0)*p[4])/4
    r=tot[t];r[0]+=1;r[1]+=pr;r[2]=max(r[2],last[:10]);r[3]=min(r[3],first[:10])
    head[t]+=1
# ledger
led=collections.defaultdict(lambda:[None])
rows=collections.defaultdict(list)
for f in glob.glob('/diagram/.tooling/logs/review-ledger/*.md'):
    for l in open(f):
        c=[x.strip() for x in l.split('|')]
        if len(c)>4 and re.match(r'2026-\d\d-\d\d$',c[1]):
            rows[c[2].strip('`').split()[0] if c[2] else '?'].append(c[1])
for n in sorted(x[:-3] for x in os.listdir('.claude/agents')):
    r=tot.get(n,[0,0,'-','-']); lr=rows.get(n,[])
    print(f"{n}\t{r[0]}\t{r[1]/1e6:.2f}\t{r[2]}\t{len(lr)}\t{max(lr) if lr else '-'}")
print('others', {k:(v[0],round(v[1]/1e6,1)) for k,v in tot.items() if not os.path.exists(f'.claude/agents/{k}.md')})
print('total price M', sum(v[1] for v in tot.values())/1e6, min(v[3] for v in tot.values()), 'ledger names', {k:len(v) for k,v in rows.items() if len(v)>20})
print('headless',head)
