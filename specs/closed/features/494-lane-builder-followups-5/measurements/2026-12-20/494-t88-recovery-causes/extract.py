# Every result the reader's rule reads as refused or failed, with its full text, its command and the next turn's tokens.
# Run: python3 extract.py <out.json>. Reads the tb12 reader's task set (its engine.py and pickles) and the builders' transcripts.
import sys,pickle,json,re
D='/home/agent/.claude/jobs/dee7e504/tmp/tb12/'
sys.path.insert(0,D);sys.dont_write_bytecode=True
import engine
keys,extra,res=pickle.load(open(D+'res.pkl','rb'))
RX=re.compile(r'^\W*(refused|error|fatal|make: \*\*\*)|REFUSED|refused:',re.I)
out=[];turns=rec=tok=rtok=0;missing=[]
for k in keys:
    seenp=set()
    for f in engine.files_by_brief(k)+engine.win_files(k,engine.intervals.get(k,[])):
        if f['sub'] or f['path'] in seenp: continue
        seenp.add(f['path'])
        use={};per={};order=[];first={};pend=[]
        try: fh=open(f['path'],errors='replace')
        except OSError: missing.append(f['path']);continue
        for l in fh:
            try:j=json.loads(l)
            except ValueError:continue
            if j.get('type') not in('assistant','user') or 'timestamp' not in j: continue
            m=j.get('message') or {};c=m.get('content')
            if j['type']=='assistant':
                i=m.get('id')
                if not i: continue
                if i not in per:
                    per[i]=[0]*4;order.append(i);first[i]=pend;pend=[]
                u=m.get('usage') or {}
                v=[u.get(x,0) or 0 for x in('input_tokens','cache_creation_input_tokens','cache_read_input_tokens','output_tokens')]
                per[i]=[max(a,b) for a,b in zip(per[i],v)]
                for b in c if isinstance(c,list) else []:
                    if b.get('type')=='tool_use': use[b['id']]=(b['name'],b.get('input') or {})
            elif isinstance(c,list):
                for b in c:
                    if b.get('type')!='tool_result': continue
                    t=b.get('content')
                    if isinstance(t,list): t=' '.join(x.get('text','') for x in t if isinstance(x,dict))
                    t=t or ''
                    if b.get('is_error') or RX.search(t[:140]):
                        n,inp=use.get(b.get('tool_use_id'),('?',{}))
                        pend.append(dict(tool=n,inp=inp,text=t[:6000],err=bool(b.get('is_error')),ts=j['timestamp']))
        for n,i in enumerate(order):
            turns+=1;s=sum(per[i]);tok+=s
            if first[i]:
                rec+=1;rtok+=s
                out.append(dict(task=k,path=f['path'],turn=n,tok=s,results=first[i]))
json.dump(out,open(sys.argv[1],'w'))
print('tasks',len(keys),'turns',turns,'recovery turns',rec,f'{100*rec/turns:.1f}%','tokens M',round(tok/1e6,1),round(rtok/1e6,1),f'{100*rtok/tok:.1f}%','results',sum(len(o['results']) for o in out),'missing files',missing)
