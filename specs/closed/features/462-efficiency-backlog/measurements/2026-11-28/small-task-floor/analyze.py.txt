#!/usr/bin/env python3
"""small-task floor: walk a builder's transcript (JSONL), book every wall second of the
builder's own clock ONCE to (segment kind, step), and print rows or totals. Read-only.
usage: analyze.py rows TASK | show TASK REGEX [chars] | totals"""
import json, sys, re, datetime as dt, statistics as st
D='/home/agent/.claude/projects/-diagram/c6fd72d1-ab6c-4736-b723-0697a1f5ca51/subagents/agent-%s.jsonl'
TASKS={'T110':'a2931934b43690862','T567':'a583ec7eff54ec3b3','T124':'af60418a39c8baf69',
       'T108':'a8e5fb36ad0c27f29','T147':'ac5a225c193808fc8','T149':'ad7e3e66e6e56d090'}
KNOWN='plan-section decide plan-delta claims-triage builder-checks builder-done rust-test format guard-edit under-load task-add crate-checks quick queue-add'.split()
STEPS=['1 read','2 red-first/repro','3 code+tests','4 checks','5 plan section','6 decide+review','7 claims','8 builder-done','9 report']
# (minute from start, step) boundaries for rows no rule decides; set by hand from `rows`
import os
BOUNDS=json.load(open(os.path.join(os.path.dirname(os.path.abspath(__file__)),'bounds.json'))) if os.path.exists(os.path.join(os.path.dirname(os.path.abspath(__file__)),'bounds.json')) else {}
def ts(s): return dt.datetime.fromisoformat(s.replace('Z','+00:00'))
def strip_heredoc(c):
    return re.sub(r"<<-?\s*'?\"?(\w+)'?\"?.*?\n\1\b", '<<HEREDOC', c, flags=re.S)
def load(task):
    rows=[]; results={}; out={}; cache={}
    for line in open(D%TASKS[task]):
        try: e=json.loads(line)
        except Exception: continue
        t=e.get('timestamp'); m=e.get('message') or {}; c=m.get('content')
        if e.get('type')=='assistant' and isinstance(c,list):
            u=m.get('usage') or {}; mid=m.get('id')
            out[mid]=max(out.get(mid,0),u.get('output_tokens') or 0)
            cache[mid]=max(cache.get(mid,0),(u.get('cache_read_input_tokens') or 0)+(u.get('cache_creation_input_tokens') or 0)+(u.get('input_tokens') or 0))
            for b in c:
                if b.get('type')=='tool_use':
                    i=b.get('input') or {}; raw=i.get('command') or i.get('file_path') or i.get('prompt') or i.get('query') or json.dumps(i)
                    mk=[]; body=raw
                    if b['name']=='Bash':
                        body=strip_heredoc(raw)
                        mk=[x for x in re.findall(r'(?:^|&&|;|\(|\|\||\bdo|\bthen)\s*(?:time\s+)?make +([a-z][a-z-]+)',body) if x in KNOWN]
                        body=re.sub(r'cd /diagram/\S+ *(&&|;) *','',body); body=re.sub(r'export SPECIFY_\S+( SPECIFY_\S+)? *(&&|;) *','',body)
                        body=body.replace('/tmp/claude-1000/-diagram/c6fd72d1-ab6c-4736-b723-0697a1f5ca51/scratchpad','$S')
                    rows.append(dict(t=ts(t),kind='call',name=b['name'],id=b['id'],d=' '.join(str(body).split()),raw=raw,mk=mk,mid=mid,bg=bool(i.get('run_in_background')),
                                     wn=len(i.get('new_string') or i.get('content') or '') ))
                elif b.get('type')=='server_tool_use':
                    rows.append(dict(t=ts(t),kind='call',name='ADVISOR',id=b['id'],d='advisor()',raw='',mk=[],mid=mid,bg=False,wn=0))
                elif b.get('type','').endswith('_tool_result'):
                    results[b.get('tool_use_id')]=(ts(t),json.dumps(b.get('content'))[:6000])
                elif b.get('type')=='text' and b.get('text','').strip():
                    rows.append(dict(t=ts(t),kind='text',name='TEXT',d=' '.join(b['text'].split()),mid=mid,mk=[]))
                elif b.get('type')=='thinking':
                    rows.append(dict(t=ts(t),kind='think',name='THINK',d='',mid=mid,mk=[]))
        elif e.get('type')=='user':
            if isinstance(c,list):
                for b in c:
                    if b.get('type')=='tool_result':
                        rc=b.get('content')
                        if isinstance(rc,list): rc=' '.join(x.get('text','') for x in rc if isinstance(x,dict))
                        results[b['tool_use_id']]=(ts(t),str(rc))
                    elif b.get('type')=='text':
                        rows.append(dict(t=ts(t),kind='user',name='NOTIF',d=' '.join(b['text'].split()),mid=None,mk=[]))
            elif isinstance(c,str):
                rows.append(dict(t=ts(t),kind='user',name='NOTIF',d=' '.join(c.split()),mid=None,mk=[]))
    rows.sort(key=lambda r:r['t'])
    t0=rows[0]['t']; cur=t0
    for r in rows:
        r['m']=(r['t']-t0).total_seconds()/60
        r['pre']=max(0.0,(r['t']-cur).total_seconds())   # seconds before this row, booked once
        r['prekind']='wait' if r['kind']=='user' else 'model'
        cur=max(cur,r['t']); r['tool']=0.0; r['res']=''
        if r['kind']=='call' and r['id'] in results:
            rt,rc=results[r['id']]; r['res']=rc
            r['tool']=max(0.0,(rt-max(cur,r['t'])).total_seconds()); cur=max(cur,rt)
    return rows,out,cache,t0,cur
def step_of(task,r,state):
    mk=r.get('mk') or []
    d=r['d']
    if r['kind']=='user':
        if r['m']<0.01: return '1 read'
        m=re.search(r'<tool-use-id>(\w+)</tool-use-id>',d)
        if m and m.group(1) in state['byid']: return state['byid'][m.group(1)]
        return state.get('waitfor') or state['cur']
    if r['name']=='Agent': return '6 decide+review'
    if r['kind']=='text' and d.startswith('STATE:'): return '9 report'
    if 'builder-done' in mk: return '8 builder-done'
    if 'decide' in mk or 'plan-delta' in mk: return '6 decide+review'
    if mk==['claims-triage']: return '7 claims'
    if 'builder-checks' in mk or 'crate-checks' in mk: return '4 checks'
    return None
def classify(task,rows):
    b=BOUNDS.get(task,{}); bounds=sorted((float(k),v) for k,v in b.get('bounds',{}).items()); ov={float(k):v for k,v in b.get('rows',{}).items()}
    state={'cur':'1 read','byid':{}}; force=b.get('force',[])
    for r in rows:
        cur='1 read'
        for m,s in bounds:
            if r['m']+1e-9>=m: cur=s
        state['cur']=cur
        s=None
        for k,v in ov.items():
            if abs(r['m']-k)<0.006: s=v
        s=s or step_of(task,r,state) or cur
        for lo,hi,fs in force:
            if lo<=r['m']<=hi: s=fs
        r['step']=s
        if r['kind']=='call': state['byid'][r['id']]=s
        if r['kind']=='call' and r.get('bg'): state['waitfor']=s
        if r['name']=='Agent': state['waitfor']='6 decide+review'
    return rows
def toolkind(r):
    if r['name']=='ADVISOR': return 'advisor'
    if r['name']=='Agent': return 'agent dispatch'
    if r['name'] in('Edit','Write'): return 'edit'
    if r['name']=='Read': return 'read'
    if r['name']!='Bash': return 'other tool'
    return 'make' if r['mk'] else 'shell'
def main():
    mode=sys.argv[1]
    if mode=='rows':
        task=sys.argv[2]; rows,out,cache,t0,end=load(task); classify(task,rows); seen=set()
        for r in rows:
            o=''
            if r['mid'] and r['mid'] not in seen: seen.add(r['mid']); o=out[r['mid']]
            print('%5.2f pre%6.1f%s tool%6.1f out%5s %-17s %-5s %s%s %s'%(r['m'],r['pre'],r['prekind'][0],r['tool'],o,r['step'],r['name'][:5],'[BG]' if r.get('bg') else '',('{'+','.join(r['mk'])+'}') if r['mk'] else '',r['d'][:int(sys.argv[3]) if len(sys.argv)>3 else 70]))
    elif mode=='show':
        task=sys.argv[2]; rows,out,cache,t0,end=load(task); n=int(sys.argv[4]) if len(sys.argv)>4 else 900
        for r in rows:
            if re.search(sys.argv[3],r['d']+' '+' '.join(r['mk'])+' '+r['name']):
                print('--- %5.2f %s {%s} %s'%(r['m'],r['name'],','.join(r['mk']),r['d'][:300])); print('    => '+' '.join(r['res'].split())[:n] if r['res'] else '')
    elif mode=='json':
        allv={}
        for task in TASKS:
            rows,out,cache,t0,end=load(task); classify(task,rows)
            S={s:dict(model=0.0,wait=0.0,tool=0.0,make=0.0,advisor=0.0,turns=set(),calls=0,makeruns=0,out=0,small=0) for s in STEPS}
            seen=set(); gaps=[]
            for r in rows:
                x=S[r['step']]
                x[r['prekind']]+=r['pre']
                if r['prekind']=='model': gaps.append((r['pre'],r['mid']))
                if r['kind']=='call':
                    x['calls']+=1
                    if r['name']=='ADVISOR': x['advisor']+=r['tool']
                    elif r['mk']: x['make']+=r['tool']; x['makeruns']+=len(r['mk'])
                    else: x['tool']+=r['tool']
                if r['mid']:
                    x['turns'].add(r['mid'])
                    if r['mid'] not in seen: seen.add(r['mid']); x['out']+=out[r['mid']]
            for s in S: S[s]['turns']=len(S[s]['turns'])
            # model seconds per message id
            per={}
            for g,mid in gaps: per[mid]=per.get(mid,0)+g
            allv[task]=dict(steps=S,wall=(end-t0).total_seconds(),permsg=[(per[m],out.get(m,0)) for m in per],permid={m:per[m] for m in per if m},ctx=[cache[m] for m in cache],
                            calls=[dict(m=r['m'],name=r['name'],tk=toolkind(r),tool=r['tool'],mk=r['mk'],bg=r.get('bg',False),step=r['step'],d=r['d'][:160],mid=r['mid'],pre=r['pre']) for r in rows if r['kind']=='call'])
        json.dump(allv,sys.stdout)
main()
