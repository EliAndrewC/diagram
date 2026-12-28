import sys,statistics as S,collections,bisect
import os;sys.path.insert(0,os.path.dirname(os.path.abspath(__file__)));sys.dont_write_bytecode=True
import after_failure as A
lane,red,tips,sub,hand=A.load();sec=A.sec
sp,fails=A.spans(lane,red,tips,sub)
mv=sorted([sec(r['utc']) for r in lane if r['event']=='moved' and not r.get('prefix')]+hand)
ends={}
for f in fails:ends.setdefault(mv[bisect.bisect_right(mv,f['at'])],[]).append(f)
g=collections.defaultdict(list);se=[]
for e,fs in ends.items():
    a=min(f['at'] for f in fs)
    for i,r in enumerate(lane):
        if r['event']=='snapshot' and a<sec(r['utc'])<e:
            n=next(x for x in lane[i+1:] if (x['event']=='run' and x['id']==r['id'] and not x.get('prefix')) or x['event'] in('stop','restart','snapshot'))
            k='cut off' if n['event']!='run' else('red again' if n['code'] else 'green')
            t=min(sec(n['utc']),e)
            if k=='red again':t=min(t,next(f['at'] for f in fails if f['id']==r['id']))
            g[k].append(((t-sec(r['utc']))/60,r['id'],len(r['changes'])))
        if a<sec(r['utc'])<=e and (r['event']=='recheck' or r['event']=='run' and r.get('prefix')):
            c='recheck' if r['event']=='recheck' else ('prefix red' if r['code'] else 'prefix green')+(' alone/before/another' if r.get('alone') or r.get('before') or r.get('another') else '')
            g[c].append((r['minutes'],r['id'],r.get('k')))
for k,v in g.items():
    x=[y[0] for y in v];print(k,len(v),'sum',round(sum(x),1),'median',round(S.median(x),1),'max',max(v))
c=collections.Counter(y[1] for k,v in g.items() if 'prefix' in k or k=='recheck' for y in v);print(c.most_common(12))
import re
for i in('check-3810','check-3811','check-3812','check-3957','check-3728','check-3795'):
    print(i,[(r['event'][:3],r.get('k'),r['code'],r['minutes'],r.get('alone'),r.get('before')) for r in lane if r.get('id')==i and (r['event']=='recheck' or r.get('prefix')and r['event']=='run')])
