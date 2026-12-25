# each reap whose why is given: the last turn of the builder's transcript, read from the end of the file last written while it lived
import json,glob,os,sys,datetime as D
L='/diagram/.git/l7r-lane/lane.jsonl'
p=lambda s:D.datetime.fromisoformat(s.replace('Z','+00:00')).timestamp()
rows=[json.loads(l) for l in open(L) if '"reap"' in l or 'run-dispatch' in l or '"owed"' in l]
tree={r['agent_log']:(r['builder'],r['utc']) for r in rows if r.get('agent_log') and r.get('builder')}
for r in rows:
    if r.get('move')!='reap' or r['why'] not in sys.argv[1:]: continue
    t,at=tree.get(r['agent_log'],(None,None))
    if not t: print(r['utc'],r['why'],'no tree'); continue
    best=None
    for f in glob.glob(os.path.expanduser('~/.claude/projects/')+t.replace('/','-').replace('.','-')+'/*.jsonl'):
        m=os.path.getmtime(f)
        if m<p(at)-60 or m>p(r['utc'])+300: continue
        with open(f,'rb') as h:
            h.seek(max(0,os.path.getsize(f)-400000)); raw=h.read().decode('utf8','replace')
        ls=[]
        for l in raw.splitlines():
            try: j=json.loads(l)
            except ValueError: continue
            if j.get('timestamp') and j.get('type') in('assistant','user') and 'message' in j: ls.append(j)
        if ls and (best is None or p(ls[-1]['timestamp'])>p(best['timestamp'])): best=ls[-1]
    n=os.path.basename(r['agent_log'])
    if not best: print(r['utc'],r['why'],n,'transcript gone'); continue
    c=best['message'].get('content')
    txt=c if isinstance(c,str) else ' '.join(str(b.get('text') or b.get('name') or b.get('content') or '')[:150] for b in c)
    print(r['utc'],'|',r['why'][:22],'|',n,'| last',best['timestamp'],best['type'],best['message'].get('stop_reason'),'|',txt[:150].replace('\n',' '))
