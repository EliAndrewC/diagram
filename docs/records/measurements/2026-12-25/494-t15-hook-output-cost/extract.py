# every hook text a model read, since FROM, with the turn after it. Usage: extract.py <shard> <shards> <out>
import json,glob,os,sys,re
FROM='2026-12-10T00:00:00'; UNTIL='2026-12-25T08:00:00'
i,n,out=int(sys.argv[1]),int(sys.argv[2]),open(sys.argv[3],'w')
import datetime
t0=datetime.datetime(2026,12,10,tzinfo=datetime.timezone.utc).timestamp()
fs=[]
for f in sorted(glob.glob(os.path.expanduser('~/.claude/projects/**/*.jsonl'),recursive=True)):
    try:
        if os.path.getmtime(f)>=t0: fs.append(f)
    except OSError: pass
fs=fs[i::n]
def txt(c):
    if isinstance(c,str): return c
    return '\n'.join(x if isinstance(x,str) else x.get('text','') for x in (c or []) if isinstance(x,(str,dict)))
files=0; turns=0
for f in fs:
    files+=1
    turn=-1; mid=None; calls={}; ev=[]; seq=[]   # seq: per turn [ts,ctx,out,[tool sigs],has_text]
    seen=set()
    try: fh=open(f,errors='replace')
    except OSError: continue
    for l in fh:
        asst='"type":"assistant"' in l and '"usage"' in l
        comp='compact_boundary' in l
        if not asst and not comp and 'hook' not in l and 'Hook' not in l: continue
        try: r=json.loads(l)
        except Exception: continue
        u=r.get('uuid')
        if u in seen: continue
        seen.add(u); ts=r.get('timestamp') or ''
        if r.get('type')=='assistant':
            m=r['message']; g=m.get('usage') or {}
            if m.get('id')!=mid:
                mid=m.get('id'); turn+=1
                seq.append([ts,(g.get('input_tokens')or 0)+(g.get('cache_read_input_tokens')or 0)+(g.get('cache_creation_input_tokens')or 0),0,[],False,g.get('cache_read_input_tokens')or 0])
            seq[-1][2]=max(seq[-1][2],g.get('output_tokens')or 0)
            for b in m.get('content') or []:
                if not isinstance(b,dict): continue
                if b.get('type')=='tool_use':
                    s=b.get('name')+' '+json.dumps(b.get('input'),sort_keys=True)
                    calls[b['id']]=s; seq[-1][3].append(s)
                elif b.get('type')=='text' and b.get('text','').strip(): seq[-1][4]=True
            continue
        if r.get('type')=='system' and r.get('subtype')=='compact_boundary':
            ev.append(dict(k='compact',turn=turn)); continue
        a=r.get('attachment') or {}
        def add(event,kind,text,tid=None):
            if text.strip() and FROM<=ts<UNTIL: ev.append(dict(k=kind,event=event,ts=ts,uuid=u,turn=turn,text=text,sig=calls.get(tid)))
        t=a.get('type')
        if t=='hook_additional_context': add(a.get('hookEvent'),'context',txt(a.get('content')),a.get('toolUseID'))
        elif t=='hook_success' and a.get('hookEvent') in('UserPromptSubmit','SessionStart'):
            add(a['hookEvent'],'context',txt(a.get('content')))
        elif r.get('type')=='user':
            c=r['message']['content']
            if isinstance(c,str):
                if c.startswith('Stop hook feedback:') or c.startswith('SubagentStop hook feedback:'): add('Stop','stop',c)
            else:
                for b in c:
                    if not isinstance(b,dict): continue
                    x=txt(b.get('content')) if b.get('type')=='tool_result' else b.get('text') or ''
                    if b.get('type')=='tool_result' and re.match(r'(Pre|Post)ToolUse:\S+ hook (err|block|stopp)',x): add('PreToolUse','refusal',x,b.get('tool_use_id'))
                    elif x.startswith('Stop hook feedback:') or x.startswith('SubagentStop hook feedback:'): add('Stop','stop',x)
    turns+=sum(1 for s in seq if FROM<=s[0]<UNTIL)
    comps=[e['turn'] for e in ev if e['k']=='compact']
    for e in ev:
        if e['k']=='compact': continue
        nx=seq[e['turn']+1:e['turn']+2]
        end=min([c for c in comps if c>e['turn']],default=turn)
        e['later']=max(0,end-e['turn'])                       # turns that carried it
        if nx: e['nctx'],e['nout'],e['ncalls'],e['ntext'],e['nread']=nx[0][1],nx[0][2],nx[0][3],nx[0][4],nx[0][5]
        else: e['nctx']=None
        e['tcalls']=len(seq[e['turn']][3]) if 0<=e['turn']<len(seq) else 0
        # a Stop block: tool calls before the turn's next stop
        if e['k']=='stop':
            j=e['turn']+1; c=[]
            nextstop=min([x['turn'] for x in ev if x['k']=='stop' and x['turn']>e['turn']],default=turn)
            for s in seq[j:nextstop+1]:
                c+=s[3]
                if not s[3]: break
            e['aftercalls']=[x[:300] for x in c[:20]]
            e['nturns']=0; e['fctx']=0; e['fout']=0; e['fread']=0
            for s in seq[j:nextstop+1]:
                e['nturns']+=1; e['fctx']+=s[1]; e['fout']+=s[2]; e['fread']+=s[5]
                if not s[3]: break
        e['file']=f; e['sub']='/subagents/' in f
        if e.get('sig'): e['sig']=e['sig'][:3000]
        if e.get('ncalls'): e['ncalls']=[x[:3000] for x in e['ncalls'][:6]]
        out.write(json.dumps(e)+'\n')
json.dump(dict(files=files,turns=turns),open(sys.argv[3]+'.meta','w'))
