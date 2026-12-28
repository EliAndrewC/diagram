# Every fix builder: how a first-hour look (started in [t,t+1h04), read at t+1h04) would have read, for starts every 30 min
import json,glob,os,re,random,statistics as st
from datetime import datetime,timedelta
A='2026-12-26T17:00';D=lambda s:datetime.fromisoformat(s[:19]);B=[]
for p in glob.glob(os.path.expanduser('~/.claude/projects/**/*.jsonl'),recursive=True):
    if os.path.getmtime(p)<1798304400: continue
    try: R=[json.loads(l) for l in open(p) if l.strip()]
    except Exception: continue
    u=next((r for r in R if r.get('type')=='user'),None)
    if not u: continue
    c=u['message']['content']; t=c if isinstance(c,str) else ' '.join(x.get('text','') for x in c if isinstance(x,dict))
    m=re.search(r'BUILDER-BRIEF \S+ ([ST]\d+[a-z]?)\S* KIND=fix\b',t)
    if not m or u.get('timestamp','')<A: continue
    ids={};cx={};ev=[]
    for r in R:
        if r.get('type') not in('user','assistant'): continue
        us=r['message'].get('usage') or {}; k=sum(us.get(a) or 0 for a in('input_tokens','cache_read_input_tokens','cache_creation_input_tokens'))
        if r['type']=='assistant': ids.setdefault(r['message']['id'],r['timestamp'])
        cc=r['message']['content']
        for x in cc if isinstance(cc,list) else []:
            if x['type']=='tool_use':
                cmd=(x['input'] or {}).get('command','') or ''
                if x['name']=='Read' or x['name']=='Bash' and 'make ' not in cmd: cx[x['id']]=k
            elif x['type']=='tool_result' and not x.get('is_error') and cx.get(x['tool_use_id'],0)>=100000:
                s=x['content'] if isinstance(x['content'],str) else ' '.join(y.get('text','') for y in x['content'])
                ev.append((r['timestamp'],len(s.encode())/1000))
    B.append((u['timestamp'],sorted(ids.values()),ev,m[1]))
def show(n,l):
    v=[sum(b for _,b in e) for _,i,e,_ in l];big=[b for _,_,e,_ in l for _,b in e]
    print(n,'builders',len(v),'mean',round(st.mean(v),1),'sd',round(st.pstdev(v),1),*[f'{lo}-{hi}: {sum(b for b in big if lo<b<=hi)/len(v):.1f}k in {sum(lo<b<=hi for b in big)/len(v):.2f}' for lo,hi in((0,8),(8,16),(16,999))])
f=[b for b in B if len(b[1])>=15];C='2026-12-28T17:26:54';M='2026-12-28T02:11'
show('before S2211',[b for b in f if b[0]<M]);show('S2211..S2538',[b for b in f if M<=b[0]<C]);show('after S2538',[b for b in f if b[0]>=C])
x=D(A);n=0;miss=0;res=[]
while x+timedelta(minutes=64)<=D(C):
    s,e=x.isoformat(),(x+timedelta(minutes=64)).isoformat()
    v=[sum(z for t,z in ev if t<=e) for st0,i,ev,_ in B if s<=st0<=e and sum(q<=e for q in i)>=15]
    if v: res.append((s[5:16],len(v),round(st.mean(v))))
    x+=timedelta(minutes=30)
print('hour looks',len(res),'over 130:',sum(r[2]>130 for r in res));print(res)
old=[sum(z for _,z in b[2]) for b in f if M<=b[0]<C];random.seed(1)
for k in(17,35,105): print('draws of',k,'over 130:',sum(st.mean(random.choices(old,k=k))>130 for _ in range(20000))/200,'%')
print('--- miss by more than 2 standard errors')
import math
se=lambda v: st.stdev(v)/math.sqrt(len(v)) if len(v)>1 else None
x=D(A);n1=n2=0
while x+timedelta(minutes=64)<=D(C):
    s,e=x.isoformat(),(x+timedelta(minutes=64)).isoformat()
    v=[sum(z for t,z in ev if t<=e) for st0,i,ev,_ in B if s<=st0<=e and sum(q<=e for q in i)>=15]
    if v and st.mean(v)>130: n1+=1; n2+= (len(v)<2 or st.mean(v)-130>2*se(v))
    x+=timedelta(minutes=30)
print('hour looks over the line',n1,'still a miss',n2)
