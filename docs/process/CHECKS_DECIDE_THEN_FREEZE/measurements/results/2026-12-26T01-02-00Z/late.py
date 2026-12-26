# usage: python3 -I late.py <dir holding copies of checks-open.json and checks-ended.jsonl>
# How long after its dispatch a check's agent returned: its kept reply's file time (its first return with words), and the time of the last
# line of its transcript (its last word, a resumed agent's too), over every dispatch of the state and of the log of ended ones.
import json,os,collections,sys,datetime
d=sys.argv[1]
rows=dict(json.load(open(d+'/checks-open.json'))['dispatches'])
for l in open(d+'/checks-ended.jsonl'):
    try: r=json.loads(l)
    except ValueError: continue
    rows.setdefault(r['tid'],r['row'])
print(len(rows),'dispatches',{k:v for k,v in collections.Counter(r['state'] for r in rows.values()).items()})
def show(name,a):
    a.sort(key=lambda x:x[0]); n=len(a)
    print(f"{name}: n {n}, min after dispatch: median {a[n//2][0]:.1f}, 99% {a[int(n*.99)][0]:.1f}, longest",[(round(x[0],1),x[1],x[2]) for x in a[-6:]])
def last(p):
    with open(p,'rb') as f:
        f.seek(max(0,os.path.getsize(p)-200000)); ls=f.read().splitlines()
    for l in reversed(ls):
        try: t=json.loads(l).get('timestamp')
        except ValueError: continue
        if t: return datetime.datetime.fromisoformat(t.replace('Z','+00:00')).timestamp()
first,end,noreply,gone=[],[],[],0
for r in rows.values():
    p=r.get('reply')
    if p and os.path.exists(p): first.append(((os.path.getmtime(p)-r['t'])/60,r['state'],r['check']))
    q=r.get('transcript')
    if q:
        if not os.path.exists(q): gone+=1; continue
        t=last(q)
        if t:
            x=((t-r['t'])/60,r['state'],r['check']); end.append(x)
            if not p: noreply.append(x)
show('first return',first); show('last word',end)
if noreply: show('last word, no reply kept',noreply)
print('transcripts gone',gone,'| rows with neither',sum(1 for r in rows.values() if not r.get('reply') and not r.get('transcript')))
ts=sorted(r['t'] for r in rows.values())
b=collections.Counter(int(t//3600) for t in ts); print('dispatches an hour: busiest',b.most_common(4),'| a day',sorted(collections.Counter(datetime.datetime.utcfromtimestamp(t).strftime('%m-%d') for t in ts).items())[-8:])
