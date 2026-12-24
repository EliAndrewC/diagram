import pickle,bisect,statistics as st,datetime as D,collections,math
u,sa,runs=pickle.load(open('/tmp/501-t40-d.pkl','rb'))
ts=lambda s:D.datetime.fromisoformat(s.replace('Z','+00:00')).timestamp()
T=[s[0] for s in sa]
def at(a,b,i):
    x=sa[bisect.bisect_left(T,a):bisect.bisect_right(T,b)+1]; return st.mean(v[i] for v in x) if x else float('nan')
W=[('A 12-20 15Z..21 15Z',"2026-12-20T15:00Z","2026-12-21T15:31Z"),('B 8 before',"2026-12-21T15:31Z","2026-12-21T19:56Z"),('C 6/4 before',"2026-12-21T19:56Z","2026-12-22T02:12Z"),('D 8 after',"2026-12-22T03:13Z","2026-12-22T19:52Z"),('E 9 after',"2026-12-22T19:52Z","2026-12-23T04:41Z"),('F 6 after',"2026-12-23T04:41Z","2026-12-24T00:39Z"),('G 7-9 after',"2026-12-24T00:39Z","2026-12-24T06:20Z")]
W=[(n,ts(a.replace('Z',':00Z')),ts(b.replace('Z',':00Z'))) for n,a,b in W]
waits=collections.defaultdict(list)
for p in u:
    if p['step']=='slot-wait': waits[p['clone'],p['make']].append(p)
def net(p):
    # a build's seconds less the slot waits inside it
    w=sum(max(0,min(p['b'],q['b'])-max(p['a'],q['a'])) for q in waits[p['clone'],p['make']] if q['a']<p['b'] and q['b']>p['a'] and (q['run']==p['run']))
    return max(0.0,p['b']-p['a']-w),w
if __name__=='__main__':
    for n,a,b in W:
        r=[x for x in runs if a<=ts(x['utc'])<b]; m=sorted(x['minutes'] for x in r); big=[x for x in m if x>=20]
        print(f"{n:22} runs {len(m):4} med {st.median(m):5.1f} p90 {m[int(.9*(len(m)-1))]:5.1f} max {m[-1]:5.1f} >=20min {len(big)} | load {at(a,b,1):5.1f} held {at(a,b,2):4.1f} rustc {at(a,b,3):4.1f} cap GiB {at(a,b,6)/2**30:.1f}")
    print('\nbefore-window check runs'); 
    for x in runs:
        if W[1][1]-3600*3<=ts(x['utc'])<W[3][1]: print(x['utc'],x['id'],x['minutes'],x['code'],round(at(ts(x['utc'])-x['minutes']*60,ts(x['utc']),1),1),round(at(ts(x['utc'])-x['minutes']*60,ts(x['utc']),2),1))
    # matched: same first crate set and step; median seconds before (A+B) vs after
    for make in('check-tier','builder-checks'):
        print('\n',make)
        for step in('build','test'):
            for n,a,b in W:
                v=[(net(p),p['comp'] or 0) for p in u if p['make']==make and p['step']==step and a<=p['a']<b and p['code']==0 and not p['only']]
                if step=='build': v=[x for x in v if x[1]>=1]
                s=[x[0][0] for x in v]; c=sum(x[1] for x in v)
                if s: print(f"{step:6}{n:22} n {len(s):5} med s {st.median(s):6.1f} sum min {sum(s)/60:7.0f} compiled {c:6} s/crate {sum(s)/c if c else 0:6.1f} slotwait min {sum(x[0][1] for x in v)/60:6.0f}")
