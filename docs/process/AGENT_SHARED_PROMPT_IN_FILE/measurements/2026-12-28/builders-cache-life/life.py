# builders' cache kept an hour against 5 minutes, repriced call by call (write 2 or 1.25, read .05; a gap over 270 s from call to call writes the whole context again at 5 min, over 3540 s at an hour)
import json,glob,os,collections as C,datetime as D
P=lambda s:D.datetime.fromisoformat(s.replace('Z','+00:00')).timestamp()
W=[('12-27 16Z to 12-28 04Z','2026-12-27T16:00','2026-12-28T04:00'),('12-28 04Z-15Z, up to 12 builders','2026-12-28T04:00','2026-12-28T15:00'),('12-28 15Z-19:30Z, 6 or fewer','2026-12-28T15:00','2026-12-28T19:30'),('12-28 19:30Z on, up to 12','2026-12-28T19:30','2027')]
R={w[0]:C.Counter() for w in W}
for f in glob.glob('/home/agent/.claude/projects/*/**/*.jsonl',recursive=True):
    if os.path.getmtime(f)<P('2026-12-27T16:00:00Z'): continue
    kind=None; calls={}
    for i,l in enumerate(open(f,errors='ignore')):
        if '"usage"' not in l and i>60: continue
        try:d=json.loads(l)
        except Exception: continue
        if d.get('type')=='agent-setting': kind=d.get('agentSetting')
        if kind is None and d.get('agentName'): kind=d['agentName']
        if i>60 and kind!='builder': break
        m=d.get('message') or {}
        if d.get('type')=='assistant' and m.get('usage'):
            u=m['usage']; calls[m.get('id')]=(P(d['timestamp']),d['timestamp'],u.get('cache_read_input_tokens',0),u.get('cache_creation_input_tokens',0),u.get('output_tokens',0))
    if kind!='builder' or len(calls)<5: continue
    c=sorted(calls.values()); w=next((w[0] for w in W if w[1]<=c[0][1]<w[2]),None)
    if not w: continue
    h=m5=o=0; g=0; p=None
    for t,_,r,k,out in c:
        o+=5*out; h+=.05*r+2*k
        if p and t-p>270: m5+=1.25*(r+k); g+=1
        else: m5+=.05*r+1.25*k
        p=t
    x=R[w]; x['n']+=1; x['hour']+=h; x['five']+=m5; x['out']+=o; x['gaps']+=g; x['cheaper5']+=m5<h; x['nogap']+=g==0
for k,x in R.items():
    if x['n']: print(k,'|',x['n'],'builders; cache price an hour',round(x['hour']/1e6,1),'M, 5 min',round(x['five']/1e6,1),'M; output',round(x['out']/1e6,1),'M; gaps over 4.5 min a builder',round(x['gaps']/x['n'],2),'; none in',x['nogap'],'; 5 min cheaper for',x['cheaper5'])
