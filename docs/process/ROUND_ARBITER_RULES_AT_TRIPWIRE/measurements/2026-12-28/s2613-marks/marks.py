# S2613: each round-arbiter run in the harness's transcripts beside the marks its bundle showed it.
# Run from a checkout's root: python3 -I marks.py <rulings.jsonl> <rows.jsonl>   (rulings.jsonl: ../s2251-stated-facts/rulings.sh)
import json,glob,os,re,sys,collections,datetime
P={'claude-sonnet-5-5':(2,2.5,4,.1,10),'claude-haiku-5-5':(.1,.125,.2,.01,.5)}
base=(4,5,8,.2,20)
ts=lambda s:datetime.datetime.fromisoformat(s.replace('Z','+00:00')).timestamp()
rulings=collections.defaultdict(list)
for l in open(sys.argv[1]):
    r=json.loads(l); rulings[r['trigger']].append(r)
TRIG=re.compile(r'^(?:\d+\t)?trigger: (\S.*?)\s*$',re.M)
HEAD=re.compile(r'^(?:\d+\t)?### Round (\d+): (\S+).*?verdict: ([^)]*)\)')
MARK=re.compile(r'^(?:\d+\t)?- (NEW|REPEATED|REVERSING): ')
OSC=re.compile(r'## Oscillation\n+(?:\d+\t)?\n*(?:\d+\t)?- (.*)')
out=open(sys.argv[2],'w')
for meta in glob.glob(os.path.expanduser('~/.claude/projects/**/agent-*.meta.json'),recursive=True):
    if json.load(open(meta)).get('agentType')!='round-arbiter': continue
    j=meta[:-10]+'.jsonl'
    if not os.path.exists(j): continue
    seen={};res=[];times=[];prompt=None;cmds=[]
    for l in open(j,errors='replace'):
        d=json.loads(l)
        if d.get('timestamp'): times.append(d['timestamp'])
        m=d.get('message') or {}
        if m.get('usage'): seen[m.get('id')]=(m['usage'],m.get('model',''))
        c=m.get('content')
        if prompt is None and m.get('role')=='user': prompt=c if isinstance(c,str) else ' '.join(b.get('text','') for b in c)
        for b in c if isinstance(c,list) else []:
            if b.get('type')=='tool_use': cmds.append(json.dumps(b['input']))
            if b.get('type')=='tool_result':
                r=b.get('content'); r=r if isinstance(r,str) else ' '.join(x.get('text','') for x in r)
                p=re.search(r'Full output saved to: (\S+)',r)
                if p and os.path.exists(p.group(1)): r=open(p.group(1),errors='replace').read()
                res.append(r)
    price=0
    for u,mod in seen.values():
        p=next((v for k,v in P.items() if mod.startswith(k)),base)
        cc=u.get('cache_creation') or {}
        h=cc.get('ephemeral_1h_input_tokens',0); w=u.get('cache_creation_input_tokens',0)-h
        price+=(u.get('input_tokens',0)*p[0]+w*p[1]+h*p[2]+u.get('cache_read_input_tokens',0)*p[3]+u.get('output_tokens',0)*p[4])/4
    man=[r for r in res if '# Round arbiter bundle' in r or '# Step-back' in r or '# Round arbiter batch' in r]
    rounds={}; osc=False; cur=None
    for r in man:
        inrounds=False
        unit=None
        for line in r.split('\n'):
            u=re.match(r'^(?:\d+\t)?## Rounds - (.*?)\s*$',line)
            if u: unit=u[1]; continue
            h=HEAD.match(line)
            if h and unit is not None: cur=(unit or '',int(h[1]),h[2]); rounds[cur]={'verdict':h[3],'marks':collections.Counter()}; continue
            if re.match(r'^(?:\d+\t)?## ',line): cur=unit=None
            k=MARK.match(line)
            if k and cur: rounds[cur]['marks'][k[1]]+=1
        o=OSC.search(r)
        if o and not o[1].startswith('none'): osc=True
    spec=[]
    for r in man:
        v=re.findall(r'^(?:\d+\t)?### Round (\d+): (CLEAR|BLOCKED)\b',r,re.M)
        if v: spec=[[int(a),b] for a,b in sorted(v,key=lambda x:int(x[0]))]; break
    trig=None
    for r in man:
        t=TRIG.search(r)
        if t: trig=t[1]; break
    if trig is None:
        t=re.search(r'((?:round|ask|hour|reversal|red-gate|cascade)[:@][^\s,;"`]+)',prompt or ''); trig=t[1].rstrip('.') if t else None
    batch=any('BATCH=1' in c and 'arbiter-ruled' in c for c in cmds)
    recorded=[r for r in res if re.search(r'^arbiter-ruled: .*(continue|accept|process-fault|change-route)',r,re.M)]
    got=None
    if times and trig in rulings:
        a,b=ts(min(times))-60,ts(max(times))+600
        got=next((x for x in rulings[trig] if a<=ts(x['utc'])<=b),None)
    row={'start':min(times) if times else '','secs':ts(max(times))-ts(min(times)) if times else 0,'price':price,'trigger':trig,'batch':batch,
         'manifest':bool(man),'recorded':bool(recorded),'rounds':[[k[0],k[1],k[2],v['verdict'],dict(v['marks'])] for k,v in sorted(rounds.items())],'osc':osc,'verdicts':spec,
         'ruling':got and got['ruling'],'tooling_fix':bool(got and got.get('tooling_fix')),'for_gm':bool(got and got.get('for_gm')),'what_len':len((got or {}).get('what') or '')}
    if got is None:
        m=re.search(r'arbiter-ruled: (\S.*?) - (continue|accept|process-fault|change-route)\b',' '.join(recorded))
        if m: row['ruling']=m[2]
    out.write(json.dumps(row)+'\n')
