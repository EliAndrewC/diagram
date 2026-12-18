"""Book every second, turn and token of each builder session in builders.tsv to one step. One JSON line a session.
steps: brief (the rules, the task line, the first plan-section), read (reading before the first write), work (writes, tests and what
follows them), plan (plan section, decide, plan review), checks (builder-checks, crate-checks, guard-messages), file (task-add),
handin (builder-done, the report), rework (all else after the first builder-done: a refusal's or conflict's answer), idle (the turn ended: until the next user record)."""
import json,re,sys,os,collections,datetime as dt,glob
def ts(s): return dt.datetime.fromisoformat(s.replace('Z','+00:00')).timestamp()
MAKE=re.compile(r'\bmake\b(?:\s+-C\s+\S+|\s+-s)*\s+([a-z][a-z-]+)')
HERE=re.compile(r"<<-?\s*['\"]?(\w+)['\"]?.*?\n\1\b",re.S)
WRITE=re.compile(r"sed -i|perl -\w*p?i|open\([^)]*['\"]w|\.write\(|write_text|>>?\s*(?!/dev/null|&|/tmp|\"?\$S|\S*\.log)\S+\.(?:rs|sh|md|toml|py|json|js|css)|git apply|guard-edit")
PLAN={'plan-section','decide','plan-delta','wait-reply','plan-review','review-ledger'}
CHECK={'builder-checks','crate-checks','guard-messages','comment-form-fix','hooks-test','closing-checks','static'}
def step(name,inp,state):
    if name=='Agent':
        return 'plan' if 'PLAN' in json.dumps(inp).upper() or 'fidelity' in str(inp.get('subagent_type')) else 'checks' if 'message' in str(inp.get('subagent_type')) else state['cur']
    if name in('Edit','Write','NotebookEdit'):
        p=inp.get('file_path','')
        if 'l7r-reports' in p or 'l7r-handoffs' in p: return 'handin'
        if '/specs/' in p and 'plan' in p: return 'plan'
        state['wrote']=True; return 'work'
    if name=='Read':
        p=inp.get('file_path','')
        if 'container/builder' in p: return 'brief'
        if '/specs/' in p and 'plan' in p and state['wrote']: return 'plan'
        return state['cur'] if state['wrote'] else 'read'
    if name!='Bash': return state['cur']
    raw=inp.get('command','') or ''; c=HERE.sub('<<H',raw); mk=MAKE.findall(c)
    if 'builder-done' in mk: state['done']=True; return 'handin'
    if any(m in CHECK for m in mk): return 'checks'
    if 'task-add' in mk: return 'file'
    if any(m in PLAN for m in mk): return 'plan' if state['wrote'] else 'brief'
    if 'rust-test' in mk: state['wrote']=True; return 'work'
    if not state['wrote'] and ('container/builder' in c or re.search(r'tasks\.md|builder-report-format',c)): return 'brief'
    if WRITE.search(raw):
        if re.search(r'specs/\S*plan',raw): return 'plan'
        state['wrote']=True; return 'work'
    if not state['wrote']: return 'read'
    return state['cur']
def usage(f):
    seen={}
    for l in open(f):
        try:r=json.loads(l)
        except ValueError: continue
        m=r.get('message') or {}
        if r.get('type')=='assistant' and m.get('usage'): seen[m.get('id')]=m['usage']
    return seen
def tok(u): return [u.get('input_tokens') or 0,u.get('cache_creation_input_tokens') or 0,u.get('cache_read_input_tokens') or 0,u.get('output_tokens') or 0]
def session(row):
    f=row[8]; ev=[]; res={}; text={}
    for l in open(f):
        try:r=json.loads(l)
        except ValueError: continue
        if not r.get('timestamp') or r.get('type') not in('user','assistant'): continue
        t=ts(r['timestamp']); m=r.get('message') or {}; c=m.get('content')
        if r['type']=='assistant': ev.append((t,'a',m))
        else:
            bl=c if isinstance(c,list) else [{'type':'text','text':str(c)}]
            rs=[b for b in bl if b.get('type')=='tool_result']
            for b in rs:
                x=b.get('content'); x=' '.join(y.get('text','') for y in x if isinstance(y,dict)) if isinstance(x,list) else str(x)
                res[b['tool_use_id']]=t; text[b['tool_use_id']]=x
            ev.append((t,'r' if rs else 'u',m))
    ev.sort(key=lambda e:e[0]); st={'cur':'brief','wrote':False,'done':False}
    sec=collections.Counter(); turns=collections.Counter(); toks=collections.defaultdict(lambda:[0,0,0,0]); by={}; use={}
    owner={}; cur=ev[0][0]; ctx=0; ended=False; handed=None; red=collections.Counter(); files=set(); ctx_hand=None; mk=collections.Counter(); runs=[]; start={}; first=None; brief_ctx=None
    for t,k,m in ev:
        gap=max(0,t-cur)
        if k=='a':
            s=None
            for b in m.get('content') or []:
                if b.get('type')=='tool_use':
                    inp=b.get('input') or {}; s=step(b['name'],inp,st)
                    if st['done'] and s!='handin': s='rework'
                    st['cur']=s; owner[b['id']]=s; start[b['id']]=(t,s,b['name'])
                    if s!='brief' and brief_ctx is None: brief_ctx=sum(tok(m['usage'])[:3])
                    if b['name']=='Bash':
                        for x in MAKE.findall(HERE.sub('<<H',inp.get('command','') or '')): mk[x]+=1
                    if b['name'] in('Edit','Write'): files.add(inp.get('file_path',''))
            s=s or by.get(m.get('id')) or st['cur']; sec[s]+=gap; ended=m.get('stop_reason')=='end_turn'
            if m.get('id'): by[m['id']]=s; use[m['id']]=m.get('usage') or {}
            if m.get('usage') and first is None: first=sum(tok(m['usage'])[:3])
            if m.get('usage'): ctx=max(ctx,sum(tok(m['usage'])[:3])); last=sum(tok(m['usage'])[:3])
        elif k=='r':
            ids=[b['tool_use_id'] for b in m['content'] if b.get('type')=='tool_result']
            sec[owner.get(ids[0],st['cur'])]+=gap
            for i in ids:
                if i in start and start[i][1] in('checks','handin','plan'): runs.append((start[i][1],start[i][2],round(t-start[i][0]),'builder-checks' in json.dumps(text[i]) or None))
                if 'handed in to the lane' in text[i] and owner.get(i)=='handin' and handed is None: handed=t; ctx_hand=last
        else: sec['idle' if ended else st['cur']]+=gap; ended=False
        cur=max(cur,t)
    for i,u in use.items():
        s=by[i]; turns[s]+=1
        for j,v in enumerate(tok(u)): toks[s][j]+=v
    sub=[0,0,0,0]; n=0
    if row[1]=='top':
        for g in glob.glob(f[:-6]+'/subagents/**/*.jsonl',recursive=True):
            n+=1
            for u in usage(g).values():
                for j,v in enumerate(tok(u)): sub[j]+=v
    return dict(start=row[0],place=row[1],feature=row[2],tasks=row[3],kind=row[4],tree=row[6],t0=ev[0][0],t1=cur,sec=dict(sec),turns=dict(turns),
      toks=dict(toks),sub=sub,subs=n,ctx=ctx,ctx_hand=ctx_hand,handed=handed,runs=runs,first=first,brief_ctx=brief_ctx,make=dict(mk),files=sorted(files),file=f)
D=os.path.dirname(os.path.abspath(__file__)); bad=0
with open(D+'/sessions.jsonl','w') as o:
    for l in open(D+'/builders.tsv'):
        row=l.rstrip('\n').split('\t')
        try: o.write(json.dumps(session(row))+'\n')
        except (FileNotFoundError,IndexError) as e: bad+=1; print('skipped',row[8],repr(e))
print('sessions skipped',bad)
