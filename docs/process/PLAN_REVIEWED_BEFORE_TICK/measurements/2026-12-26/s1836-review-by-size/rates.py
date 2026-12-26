# S1836: what the plan reviews found, by the size of the change handed in and by place. usage: rates.py <dir of reviews.json, blocks.json>
import json,sys,subprocess,re,collections,statistics as st
from concurrent.futures import ThreadPoolExecutor
from classes import CLASS
d=sys.argv[1]; R=[r for r in json.load(open(d+'/reviews.json')) if r['code'] and r['n']>0]; B=json.load(open(d+'/blocks.json'))
cl={(b['commit'],b['t0'],b['task']):CLASS[i] for i,b in enumerate(B)}
SP=re.compile(r'^(rust/guard/|scripts/hooks/|rust/gate/crates/(lane|land|branches|snapshot|task_tree|task_tick|pool|record)[a-z_]*/|scripts/gates/|scripts/lane|rust/gate/crates/[a-z_]*(git|merge|push|tier|stag)[a-z_]*/)')
def place(c):
    f=[x for x in subprocess.run(['git','-C','/diagram','show','--format=','--name-only',c,'--','*.rs','*.sh'],capture_output=True,text=True).stdout.split('\n') if x and not re.search(r'(^|/)tests?(/|\.)|^tests/|_test',x)]
    return 'guard/runner/git' if any(SP.match(x) for x in f) else 'rest'
C=sorted({r['commit'] for r in R})
with ThreadPoolExecutor(8) as X: pl=dict(zip(C,X.map(place,C)))
bands=[(1,4),(5,9),(10,24),(25,49),(50,99),(100,10**9)]
def band(n): return next(f'{a}-{b}' if b<10**9 else '100+' for a,b in bands if a<=n<=b)
def row(name,v):
    if not v: return
    k=[cl.get((r['commit'],r['t0'],r['task'])) for r in v]; n=len(v)
    s,e,p=(k.count(x) for x in 'SEP'); ed=lambda x:sum(1 for r,c in zip(v,k) if c==x and r['src'])
    ch={r['commit'] for r in v}; cs={r['commit'] for r,c in zip(v,k) if c=='S'}; ce={r['commit'] for r,c in zip(v,k) if c=='E'}-cs
    print(f"| {name} | {n} | {s} ({100*s/n:.0f}%) | {e} ({100*e/n:.0f}%) | {p} | {ed('S')}, {ed('E')} | {len(ch)} | {len(cs)} ({100*len(cs)/len(ch):.0f}%) | {len(ce)} ({100*len(ce)/len(ch):.0f}%) | {sum(r['wall'] for r in v)/60:.0f} |")
print('| lines | reviews | serious | edge case | paperwork | source edited after (S, E) | changes | with serious | with edge case alone | review min |\n|---|---|---|---|---|---|---|---|---|---|')
row('all',R)
for a,b in bands: row(band(a),[r for r in R if a<=r['n']<=b])
for w in ('guard/runner/git','rest'):
    row('**'+w+'**',[r for r in R if pl[r['commit']]==w])
    for a,b in bands: row(w+' '+band(a),[r for r in R if a<=r['n']<=b and pl[r['commit']]==w])
row('under 10',[r for r in R if r['n']<10]); row('under 25',[r for r in R if r['n']<25])
print('\nblocks of changes under 25 lines:')
for i,b in enumerate(B):
    if b['n']<25: print(i,CLASS[i],b['n'],pl[b['commit']],b['task'],b['commit'][:10],'src edits after',b['src'])
print('\nfiner:'); 
for a,b in [(50,74),(75,99),(100,124),(125,149),(150,199),(200,299),(300,10**9)]: row(f'{a}-{b if b<10**9 else ""}',[r for r in R if a<=r['n']<=b])
row('under 50',[r for r in R if r['n']<50]); row('under 100',[r for r in R if r['n']<100]); row('first rounds under 100',[r for r in R if r['n']<100 and not any(q['commit']==r['commit'] and q['t0']<r['t0'] for q in R)])
# the change grew after its block, so its size at the hand-in overstates its size at the review: each blocked change whose source was
# edited after the block taken at half, then a quarter, of its lines
for part in (.5,.25):
    ed={r['commit'] for r in R if r['verdict']=='BLOCKED' and r['src']}
    print(f'\nblocked and edited changes taken at {part} of their lines:')
    for a,b in bands: row(band(a),[r for r in R if a<=max(1,r['n']*(part if r['commit'] in ed else 1))<b+1])
    row('under 100',[r for r in R if r['n']*(part if r['commit'] in ed else 1)<100]); row('under 50',[r for r in R if r['n']*(part if r['commit'] in ed else 1)<50])
