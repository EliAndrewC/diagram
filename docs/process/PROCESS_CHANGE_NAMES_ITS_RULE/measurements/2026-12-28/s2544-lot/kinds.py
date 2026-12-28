# spec-fidelity runs of the S2536 day, by what each judged; price, calls, and what entered from history commands
import json,re,collections,statistics as st,sys
K=collections.defaultdict(list)
ex={}
for l in open('/tmp/standalone-s2536-runs.jsonl'):
    r=json.loads(l)
    if not str(r['who']).startswith('spec-fidelity'): continue
    if not ('2026-12-27T16'<=r['t0']<'2026-12-28T16'): continue
    f=r['first']
    k='landed (hand fix/small)' if 'hand fix' in f or 'fix made by hand' in f else 'rule alone' if 'OWES NO PLAN REVIEW' in f or 'process rule alone' in f or 'judge its process rule' in f else 'plan review' if 'PLAN REVIEW' in f or 'plan review' in f.lower() else 'other'
    K[k].append(r); ex.setdefault(k,f[:500])
for k,v in K.items():
    p=[r['price'] for r in v]
    parts=collections.Counter()
    for r in v:
        for a,b in r['parts'].items(): parts[a]+=b[0]+b[1]
    print(k,len(v),'M %.1f'%(sum(p)/1e6),'median k %.0f'%(st.median(p)/1e3),'calls',st.median(r['n'] for r in v),'later-tier',sum(r['who']!='spec-fidelity' for r in v))
    print('   ',[(a,'%.1fM'%(b/1e6)) for a,b in parts.most_common(7)])
    print('   e.g.',ex[k].replace('\n',' ')[:400])
v=sorted(K['landed (hand fix/small)'] or K['plan review'],key=lambda r:r['price'])[len(K['landed (hand fix/small)'] or K['plan review'])//2]
for s in v['seq']: print(s[1],s[2],round(s[3]),[(a[0],a[2][:230],a[3]) for a in s[4]])
