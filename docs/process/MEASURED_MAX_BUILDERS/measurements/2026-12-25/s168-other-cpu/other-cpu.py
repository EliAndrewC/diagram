# 499 T83's other-cpu-cores: another container's CPU against our builds. Read-only. argv: the l7r-events directory, the end (UTC).
import json,glob,sys,bisect,collections,statistics as st
from datetime import datetime,timezone
E=sys.argv[1];END=sys.argv[2]
P=lambda s:datetime.fromisoformat(s.replace('Z','+00:00')).timestamp()
Z=lambda t:datetime.fromtimestamp(t,timezone.utc).strftime('%m-%dT%H:%M:%SZ')
S=[]
for f in glob.glob(E+'/samples/mem-samples*.jsonl'):
  for l in open(f):
    d=json.loads(l)
    if d['utc']>END: continue
    c=[x['cpu_cores'] for x in d.get('others') or [] if x.get('cpu_cores') is not None]
    if c:S.append((P(d['utc']),max(c),len(d.get('held') or []),d.get('load1') or 0,(d.get('own') or {}).get('cpu_some',[0,0,0])[1]))
S.sort();T=[s[0] for s in S]
print('samples with a CPU reading of another container',len(S),Z(T[0]),Z(T[-1]))
L=[.25,.5,.75,1,1.5,2,2.5,3,4,5]
print('\nA. line | samples over | share % | runs (gap<=60s) | longest run s | steps down taken (300 s gap, 300 s quiet) | hours held one down')
for x in L:
  o=[t for t,c,*_ in S if c>x];runs=[]
  for t in o:
    if runs and t-runs[-1][1]<=60:runs[-1][1]=t
    else:runs.append([t,t])
  steps=0;held=0;last=-1e9;prev=None
  for t in o:
    if t-last>=300:steps+=1;last=t
    held+=min(300,t-prev) if prev else 0;prev=t
  held+=300 if o else 0
  print(x,len(o),round(100*len(o)/len(S),3),len(runs),round(max([b-a for a,b in runs],default=0)),steps,round(held/3600,2))
B=[];W=[]
for f in glob.glob(E+'/*.jsonl'):
  for l in open(f,errors='replace'):
    if '"Phase"' not in l or '"rust"' not in l: continue
    try:d=json.loads(l)
    except ValueError:continue
    if d.get('step') not in('build','slot-wait') or not d.get('t1') or not d.get('t0'):continue
    a,b=P(d['t0']),P(d['t1'])
    if a<T[0] or b>T[-1]:continue
    (B if d['step']=='build' else W).append((a,b,d.get('code')))
print('\nbuilds',len(B),'slot waits',len(W))
hrs=collections.defaultdict(list)
for s in S:hrs[int(s[0]//3600)].append(s)
hb=collections.defaultdict(list);hw=collections.Counter()
for a,b,c in B:
  if c==0 and b-a>=20:hb[int(a//3600)].append(b-a)
for a,b,_ in W:
  while a<b:
    h=int(a//3600);e=min(b,(h+1)*3600);hw[h]+=(e-a)/60;a=e
F=[(max(s[1] for s in v),st.mean(s[2] for s in v),hw[h],hb[h],st.mean(s[1] for s in v)) for h,v in hrs.items() if len(v)>=60]
print('\nB. clock hours by whether another container passed the line in it; trees held 4 or more')
print('line | side | hours | mean trees | slot-wait min per tree-hour, median | build s, median of builds>=20s | builds')
for x in L:
  for n,g in(('under',[r for r in F if r[1]>=4 and r[0]<=x]),('over',[r for r in F if r[1]>=4 and r[0]>x])):
    if g:
      bs=[y for r in g for y in r[3]]
      print(x,n,len(g),round(st.mean(r[1] for r in g),1),round(st.median(r[2]/r[1] for r in g),1),round(st.median(bs)) if bs else '-',len(bs))
print('\nC. builds of 20 s or more, by the highest reading while each ran, and by its mean; held trees; length grows with the maximum, so the mean is the fair one')
R=[]
for a,b,c in B:
  if c!=0 or b-a<20:continue
  v=S[bisect.bisect_left(T,a):bisect.bisect_right(T,b)]
  if v:R.append((b-a,max(s[1] for s in v),st.mean(s[1] for s in v),st.mean(s[2] for s in v),st.mean(s[4] for s in v)))
for i,n in((1,'max'),(2,'mean')):
  for lo,hi in((0,.25),(.25,.5),(.5,1),(1,1.5),(1.5,2),(2,3),(3,99)):
    g=[r for r in R if lo<=r[i]<hi]
    if g:print(n,lo,hi,'builds',len(g),'median s',round(st.median(r[0] for r in g)),'trees',round(st.mean(r[3] for r in g),1),'own cpu stall60 %',round(st.mean(r[4] for r in g),1))
print('\nD. 5-minute means of the other container: over 1, 2, 3 cores');M=[]
j=0;tot=0
for i in range(len(S)):
  tot+=S[i][1]
  while T[i]-T[j]>300:tot-=S[j][1];j+=1
  if T[i]-T[j]>240:M.append(tot/(i-j+1))
print(len(M),[sum(m>x for m in M) for x in(1,2,3)],'highest',round(max(M),2))
