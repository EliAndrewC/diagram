# How often each rule for a stage's slow climb would have spoken, asked every hour over the lane's log (F530.T12).
#   python3 replay.py /diagram/.git/l7r-lane/lane.jsonl
# Each saying: the hour, then the median now/before, then the minutes a change now/before. check is promotion, land is validation.
import sys,json,statistics as s,datetime as D
P=lambda u:D.datetime.strptime(u[:19],'%Y-%m-%dT%H:%M:%S').timestamp()
R={'check':[],'land':[]};n={};seen=set()
for l in open(sys.argv[1]):
    try:o=json.loads(l)
    except:continue
    c=o.get('tier')=='check';t='check' if c else 'land';i=o.get('id' if c else 'batch');e=o.get('event')
    if e==('snapshot' if c else 'batch') and i:n[(t,i)]=len(o.get('changes') or [])
    if e==('run' if c else 'landed') and (t,i) not in seen:
        seen.add((t,i))
        if (o.get('code') or 0)==0 and not o.get('red') and o.get('landed')!=[] and o.get('minutes') is not None:
            R[t].append((P(o['utc']),o['minutes'],n.get((t,i),0)))
day=86400
#print('changes 0:',{t:sum(r[2]==0 for r in R[t]) for t in R},{t:len(R[t]) for t in R})
def stat(w):
    return s.median(m for _,m,_ in w), sum(m for _,m,_ in w)/max(1,sum(c for *_,c in w)), s.median(c for *_,c in w)
def run(X,F,MINN,lo,hi,both=True,quiet=7):
  out={}
  for t in R:
    said=None;hits=[];standing=0;hours=0
    x=R[t][0][0]+hi*day
    while x<=R[t][-1][0]:
        hours+=1
        now=[r for r in R[t] if x-day<r[0]<=x]; bef=[r for r in R[t] if x-hi*day<r[0]<=x-lo*day]
        if len(now)>=MINN and len(bef)>=MINN:
            p,q=stat(now),stat(bef)
            if p[0]>=X*q[0] and p[0]-q[0]>=F and (not both or p[1]>=X*q[1]):
                standing+=1
                if said is None or x-said[0]>=quiet*day or p[0]>=X*said[1]:
                    said=(x,p[0]);hits.append(D.datetime.fromtimestamp(x).strftime('%m-%dT%H')+' %.1f/%.1f %.1f/%.1f'%(p[0],q[0],p[1],q[1]))
        x+=3600
    out[t]=(standing,hours,len(hits),hits)
  return out
RULES=[('as built: 1.5 x, both figures',(1.5,2,5,3.5,10.5)),('the median alone',(1.5,2,5,3.5,10.5,False)),('1.25 x',(1.25,2,5,3.5,10.5)),
  ('2 x',(2,2,5,3.5,10.5)),('the 7 days just before',(1.5,2,5,1,8)),('the one day a week before',(1.5,2,5,7,8))]
for name,a in RULES:
    print(name)
    for t,v in run(*a).items(): print('  %s: %d of %d hours stand, said %d: %s'%(t,v[0],v[1],v[2],'; '.join(v[3])))
print('by the week')
def week(w): return len(w),round(s.median(m for _,m,_ in w),1),round(sum(m for _,m,_ in w)/sum(c for *_,c in w),2),round(sum(c for *_,c in w)/len(w),1)
for t in R:
    x=P('2026-11-29T00:00:00')
    while x<R[t][-1][0]:
        w=[r for r in R[t] if x<r[0]<=x+7*day]
        if w: print('  '+t,D.datetime.fromtimestamp(x).strftime('%m-%d'),*week(w))
        x+=7*day
