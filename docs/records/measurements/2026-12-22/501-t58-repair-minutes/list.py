import json,sys,collections
C='/diagram/.git'
def rd(p):
    for l in open(p,errors='replace'):
        try: yield json.loads(l)
        except Exception: pass
kind={}
for v in rd(C+'/l7r-lane/repairs.jsonl'): kind[v['repair']]=v
R=collections.defaultdict(list)
for v in rd(C+'/builder-pool.log'):
    r=v.get('repair') or v.get('repair_of') or v.get('moot') if v.get('event') in('brief','done','moot','withdrawn') else None
    if v.get('utc','')>='2026-12-01' and r and str(r)[0]=='r' and str(r)[1:].isdigit(): R[r].append(v)
import datetime as d
T=lambda s:d.datetime.fromisoformat(s.replace('Z','+00:00')).timestamp()
c=collections.Counter()
for r,vs in sorted(R.items(),key=lambda x:int(x[0][1:])):
    b=[v for v in vs if v['event']=='brief']; e=[v for v in vs if v['event']!='brief']
    k=kind.get(r,{})
    typ=k.get('kind','?')+'/'+('check' if str(k.get('batch','')).startswith('check') else 'lane')
    c[typ,bool(b),e[-1]['event'] if e else 'none']+=1
    if int(r[1:])>=655 and b: print(r,typ,k.get('why'),len(b),b[0]['utc'][5:16],b[0]['tree'][-3:],[(v['event'],v['utc'][5:16]) for v in e], round((T(e[-1]['utc'])-T(b[0]['utc']))/60) if e else '-', len(k.get('units',[])))
for x in sorted(c.items(),key=str): print(x)
