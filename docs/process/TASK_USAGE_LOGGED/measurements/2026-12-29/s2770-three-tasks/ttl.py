# per run: the turns whose cache was lost, the gap before them, and which life (1 h or 5 min) the writes before and after had
import json,sys,datetime as D,collections as C
import os; W=os.environ['OUT']+'/'
R={r['f']:r for r in map(json.loads,open(W+'runs.jsonl'))}
p=lambda t:D.datetime.fromisoformat(t.replace('Z','+00:00')).timestamp()
def calls(f):
    o={}
    for l in open(f,errors='replace'):
        if '"assistant"' not in l: continue
        d=json.loads(l)
        if d.get('type')!='assistant': continue
        m=d['message'];u=m.get('usage') or {}
        if m.get('model')=='<synthetic>' or not u: continue
        cc=u.get('cache_creation') or {}
        w1=cc.get('ephemeral_1h_input_tokens',0)
        if m['id'] not in o: o[m['id']]=dict(t=d['timestamp'],w1=w1,w5=u.get('cache_creation_input_tokens',0)-w1,r=u.get('cache_read_input_tokens',0),req=d.get('promptCacheRequested'),rr=d.get('requestedModel'),st=u.get('service_tier'),end=d['timestamp'])
        o[m['id']]['end']=d['timestamp']
    return list(o.values())
if __name__=='__main__':
    S=[r for r in R.values() if r['who']=='builder' and '/subagents/' not in r['f'] and r['t0']>=sys.argv[1]]
    flip=[];lost=[]
    hours=C.defaultdict(lambda:[0,0,0])
    for r in S:
        c=calls(r['f']); 
        for a,b in zip(c,c[1:]):
            h=b['t'][5:13]; hours[h][0]+=b['w1'];hours[h][1]+=b['w5']
            if b['r']<.6*(a['r']+a['w1']+a['w5']) and a['r']+a['w1']+a['w5']>30000: lost.append((r['f'].split('projects/')[1][:45],(r['task'] or [0,0])[1],b['t'],round(p(b['t'])-p(a['end'])),b['w1'],b['w5'],b['r'],a['w1']>0,a['req'],b['req']))
            if (a['w1']>0)!=(b['w1']>0) and b['w1']+b['w5']>0: flip.append(((r['task'] or [0,0])[1],b['t'],'to 1h' if b['w1'] else 'to 5m',a['req'],b['req']))
    print(len(S),'builders');print('LOST',len(lost),sum(x[4]+x[5] for x in lost)); [print(' ',x) for x in sorted(lost,key=lambda x:x[2])]
    print('FLIPS',len(flip)); [print(' ',x) for x in sorted(flip,key=lambda x:x[1])[:60]]
    print('written k by hour: 1h, 5m'); [print(h,round(v[0]/1e3),round(v[1]/1e3)) for h,v in sorted(hours.items())]
