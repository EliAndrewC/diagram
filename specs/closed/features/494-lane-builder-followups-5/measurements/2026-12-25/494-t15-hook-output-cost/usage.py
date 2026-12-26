# every turn's tokens, 2026-12-15 to 2026-12-25, once a message id: the denominator
import json,glob,os,re,datetime,collections
t0=datetime.datetime(2026,12,15,tzinfo=datetime.timezone.utc).timestamp();ids={};D=collections.defaultdict(lambda:[0,0,0,0])
rx=lambda k:re.compile('"%s":(\\d+)'%k)
A,B,C,O=rx('input_tokens'),rx('cache_read_input_tokens'),rx('cache_creation_input_tokens'),rx('output_tokens')
I=re.compile(r'"id":"(msg_[^"]+)"');TS=re.compile(r'"timestamp":"(2026-12-\d\d)')
for f in glob.glob(os.path.expanduser('~/.claude/projects/**/*.jsonl'),recursive=True):
    try:
        if os.path.getmtime(f)<t0: continue
        fh=open(f,errors='replace')
    except OSError: continue
    for l in fh:
        if '"type":"assistant"' not in l: continue
        i=I.search(l);t=TS.findall(l)
        if not i or not t or not '2026-12-15'<=t[-1]<'2026-12-25': continue
        j=l.rfind('"usage":{');u=l[j:]
        v=[int((r.search(u) or [0,0])[1]) for r in(A,B,C,O)]
        old=ids.get(i[1]); ids[i[1]]=(t[-1],max(v,old[1]) if old else v)
for d,v in ids.values():
    for k in range(4): D[d][k]+=v[k]
T=[0]*4;n=len(ids)
for d in sorted(D):
    print(d,D[d]); T=[a+b for a,b in zip(T,D[d])]
print('turns',n,'in,read,write,out',T,'raw/day',sum(T)/10,'weighted/day',(T[0]+.1*T[1]+1.25*T[2]+5*T[3])/10)
