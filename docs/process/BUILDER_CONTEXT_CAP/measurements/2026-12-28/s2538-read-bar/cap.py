# S2538: who passes the cap, by hours and by what entered; and what a flat 24,000 would add to each peak. Reads before.jsonl (bar.py from 2026-12-26T17:00 to 12-28T02:11) and after.jsonl
import json,re,statistics as st,collections as C
K=3.3
def tx(c): return c if isinstance(c,str) else ''.join(x.get('text','') for x in c or [] if isinstance(x,dict))
def group(cmd,name):
    if name in('Edit','Write'): return 'edit tools'
    if name=='Agent': return 'dispatch'
    if 'plan-section' in cmd: return 'plan-section'
    if 'make decide' in cmd or 'rule-history' in cmd: return 'decide'
    if 'make ' in cmd: return 'other make'
    if 'instructions/builder' in cmd: return 'rules'
    if re.search(r'docs/process|\.claude|CLAUDE\.md',cmd): return 'process pages'
    if re.search(r'<<|sed -i',cmd): return 'editing scripts'
    if re.search(r'git ',cmd): return 'git'
    if re.search(r'\.rs|rust/',cmd): return 'code'
    return 'other reads'
for nm in('before','after'):
    R=[r for r in map(json.loads,open(nm+'.jsonl')) if r['kind']=='fix' and r['n']>=15]
    G=C.defaultdict(float); Q=C.defaultdict(float); first=[]; ot=[]; hi=sum(r['peak']>3e5 for r in R)
    for r in R:
        use={}; o={}; c0=None
        for l in open(r['f'],errors='replace'):
            try:d=json.loads(l)
            except ValueError: continue
            m=d.get('message') or {}; c=m.get('content')
            if d.get('type')=='assistant':
                u=m.get('usage') or {}; o[m.get('id')]=u.get('output_tokens',0)
                if c0 is None: c0=u.get('input_tokens',0)+u.get('cache_read_input_tokens',0)+u.get('cache_creation_input_tokens',0)
                for b in c or []:
                    if b.get('type')=='tool_use': i=b.get('input') or {}; use[b['id']]=(i.get('command') or i.get('file_path') or '',b['name'])
            elif d.get('type')=='user' and isinstance(c,list):
                for b in c:
                    if b.get('type')=='tool_result':
                        k=group(*use.get(b.get('tool_use_id'),('',''))); n=len(tx(b.get('content')))/K; G[k]+=n/len(R)
                        if r['peak']>3e5: Q[k]+=n/hi
        first.append(c0); ot.append(sum(o.values()))
    print(nm,len(R),'opening',st.median(first),'written',round(st.mean(ot)),'written, past cap',round(st.mean(t for t,r in zip(ot,R) if r['peak']>3e5)))
    print('  all:',{k:round(v) for k,v in sorted(G.items(),key=lambda x:-x[1])}); print('  past cap:',{k:round(v) for k,v in sorted(Q.items(),key=lambda x:-x[1])})
    H=C.defaultdict(list)
    for r in R: H[r['t0'][5:10]+' '+str(int(r['t0'][11:13])//6*6).zfill(2)].append(r['peak']>3e5)
    print('  by 6 h:',{k:f'{sum(v)}/{len(v)}' for k,v in sorted(H.items())})
R=[r for r in map(json.loads,open('after.jsonl')) if r['kind']=='fix' and r['n']>=15]
for flat in(12000,16000,24000):
    more=0;new=0;p=0;c=0;gone=0
    for r in R:
        add=0;tu=C.defaultdict(list)
        for x in r['ref']:
            ok=x['bar']==8000 and x['ask']<=flat; tu[x['n']].append(ok)
            if ok:
                k=max(0,x['ask']-x['back'])/K; add+=k; p+=k*(2+.05*x['left']); c+=(x['msg']+x['cmd'])/K*(2+.05*x['left'])+x['cmd']/K*5+(x['ctx']*.05 if x['whole'] else 0)
        gone+=sum(all(v) for v in tu.values()); more+=add; new+=r['peak']<=3e5<r['peak']+add
    t=sum(len({x['n'] for x in r['ref']}) for r in R)
    print(f'flat late bar {flat}: turns with a refusal {t/len(R):.2f} -> {(t-gone)/len(R):.2f}; {more/len(R):.0f} tokens more a builder; {new} more past 300k; price let in {p/1e6:.2f} M, saved {c/1e6:.2f} M')
t=sum(len({x['n'] for x in r['ref'] if x['ask']>30000}) for r in R); print('turns with one asking over 30000 bytes', t/len(R))
