# S2613: the tallies of results.md, from marks.py's rows.  python3 -I tally.py rows.jsonl
import json,sys,collections,statistics
R=[json.loads(l) for l in open(sys.argv[1])]
M=lambda v:sum(r['price'] for r in v)/1e6
def line(n,v):
    c=collections.Counter(r['ruling'] for r in v)
    print(f"{n}: {len(v)} runs, {M(v):.1f} M; " + ', '.join(f"{k} {x}" for k,x in c.most_common()))
line('all',R)
kind=lambda r:'batch' if r['batch'] else (r['trigger'] or '?').split(':')[0]
for k in sorted({kind(r) for r in R}): line(' '+k,[r for r in R if kind(r)==k])
marked=[r for r in R if r['rounds']]
line('with round marks',marked); line(' of them, single unit',[r for r in marked if not r['batch']])
for k,v in collections.Counter(x[2] for r in marked for x in r['rounds']).most_common(8): print('  check',k,v)
def last(r):
    u={}
    for x in r['rounds']:
        if x[0] not in u or x[1]>u[x[0]][1]: u[x[0]]=x
    return list(u.values())
def cls(r):
    if r['osc'] or any(x[4].get('REVERSING') for x in last(r)): return 'A reversing or oscillation'
    l=last(r)
    if all(x[3].startswith('clean') or x[3]=='clear' for x in l): return 'B last round clean'
    n=sum(x[4].get('NEW',0) for x in l); p=sum(x[4].get('REPEATED',0) for x in l)
    if n==0 and p: return 'C last round all REPEATED'
    if n: return 'D last round holds a NEW finding'
    return 'E findings verdict, no mark'
for k in sorted({cls(r) for r in marked}): line(' '+k,[r for r in marked if cls(r)==k])
hit=lambda r:{'A':'process-fault','B':'accept','C':'accept','D':'continue'}.get(cls(r)[0])
for k in 'BC':
    v=[r for r in marked if cls(r)[0]==k]
    a=[r for r in v if r['ruling']=='accept']; bare=[r for r in a if not r['tooling_fix'] and not r['for_gm']]
    line(f' {k} accept with no tooling_fix or for_gm',bare)
    s=sorted(x['price']/1e6 for x in v) or [0]; print(f"  price per run median {statistics.median(s):.3f} max {s[-1]:.3f}")
ruled=[r for r in marked if r['ruling']]; print('A-D as a script agrees on',sum(hit(r)==r['ruling'] for r in ruled),'of',len(ruled),'ruled; always accept on',sum(r['ruling']=='accept' for r in ruled))
line('no marks at all',[r for r in R if not r['rounds']])
for k in ('batch','round','ask'): line('  marked, '+k,[r for r in marked if kind(r)==k])
print('  marked, triggers',collections.Counter(r['trigger'].split('|')[0].split(':')[0]+':'+(r['trigger'].split('|')[0].split(':')[1] if '|' in r['trigger'] else '') for r in marked))

print('secs median',statistics.median(r['secs'] for r in R),'price median',statistics.median(r['price'] for r in R)/1e6,'max',max(r['price'] for r in R)/1e6)
line('tooling_fix asked',[r for r in R if r['tooling_fix']]); line('for_gm asked',[r for r in R if r['for_gm']])
line('spec-fidelity rounds',[r for r in R if (r['trigger'] or '').startswith('round:spec-fidelity')])
# runs that recorded no ruling: whether `arbiter-ruled` refused a single ruling for the batch rule (FR-017)
import glob,os,re
T={}
for meta in glob.glob(os.path.expanduser('~/.claude/projects/**/agent-*.meta.json'),recursive=True):
    if json.load(open(meta)).get('agentType')=='round-arbiter' and os.path.exists(meta[:-10]+'.jsonl'): T[meta]=open(meta[:-10]+'.jsonl').read()
none=[r for r in R if r['ruling'] is None]
ref=[r for r in none if any(r['start'] in t and 'round trigger(s) are owed with it' in t for t in T.values())]
line('recorded nothing',none); line(' of them, refused under FR-017',ref)
print('  by day',dict(sorted(collections.Counter(r['start'][:10] for r in ref).items())))
later={r['trigger'] for r in R if r['ruling']}
print('  trigger ruled by another run',sum(r['trigger'] in later for r in ref),'of',len(ref))
# spec-fidelity rounds: the bundle shows each round's verdict, no marks
sp=[r for r in R if (r['trigger'] or '').startswith('round:spec-fidelity') and not r['batch']]
line('spec-fidelity single',sp); line(' plan sections',[r for r in sp if '|plan:' in r['trigger']])
for k in ('CLEAR','BLOCKED',None):
    v=[r for r in sp if (r['verdicts'][-1][1] if r['verdicts'] else None)==k]
    line(f' last round {k}',v); line('   with no tooling_fix',[r for r in v if not r['tooling_fix']])
line('plan sections at round 3 (below S132\'s cap of 4)',[r for r in sp if '|plan:' in r['trigger'] and r['trigger'].endswith('@3')])
print(collections.Counter(r['trigger'].rsplit('@',1)[1] for r in sp if '|plan:' in r['trigger']))
# rounds answered with a passing verdict word that still show a NEW or REPEATED mark
seenr={(r['trigger'].split('@')[0],x[0],x[1],x[2],x[3],json.dumps(x[4])) for r in R for x in r['rounds']}
c=collections.Counter((x[3],x[4]) for x in seenr); m=collections.Counter((x[3],x[4]) for x in seenr if x[5]!='{}')
for k in sorted(c): print('  round verdict',k,'rounds',c[k],'with a mark',m[k])
line('plan sections, last round CLEAR, at round 4 or later',[r for r in sp if '|plan:' in r['trigger'] and not r['trigger'].endswith('@3') and r['verdicts'] and r['verdicts'][-1][1]=='CLEAR'])
