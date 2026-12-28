# S2546: why a task's second and later builders were started, and what those after a stop at the cap read again. Read-only.
# usage: why.py <runs.jsonl of ../../../../TASK_USAGE_LOGGED/measurements/2026-12-28/s2536-tokens/split.py>
import sys
import json,re,collections as C,statistics as st
A=[json.loads(l) for l in open(sys.argv[1])]
B=sorted([r for r in A if r['who']=='builder' and r['task']],key=lambda r:r['t0'])
P=re.compile(r'(?:rust|scripts|docs|\.claude|specs)/[\w./-]+\.\w+')
def files(r):
    out=C.Counter()
    for s in r['seq']:
        for t in s[4]:
            if t[1] in('Read','Bash'):
                ps=set(P.findall(t[2]))
                for p in ps: out[p]+=t[3]/max(1,len(ps))
    return out
def edits(r): return [i for i,s in enumerate(r['seq']) if any(t[0]=='editing' for t in s[4])]
prev={};g=C.defaultdict(list)
for r in B:
    k=tuple(r['task'][:2]);p=prev.get(k);prev[k]=r
    if not p: continue
    peak=max(s[1] for s in p['seq']);l=p['last']
    c=('repair of a red batch' if 'REPAIR r' in r['first'] else 'closing half' if r['task'][2]=='closing-half' and p['task'][2]=='build-half' else
       'light tree turned back' if re.search(r'refs/l7r/keep/\S*light|light tree',l) else 'waited, nothing built' if 'stopped before building' in l else
       'context cap' if peak>=295000 and 'handed in: ' not in l else 'handed in, briefed again' if 'handed in: ' in l else 'ended mid-work, peak under cap')
    g[c].append((p,r))
for c,x in sorted(g.items(),key=lambda q:-sum(r['price'] for _,r in q[1])):
    print(f"{c}: {len(x)} runs, {sum(r['price'] for _,r in x)/1e6:.1f} M, middle {st.median(r['price'] for _,r in x)/1e3:.0f} k")
    if len(x)<9: print('   ',[p['task'][1] for p,_ in x])
x=g['context cap']
e=lambda r:next((i for i,s in enumerate(r['seq']) if any(t[0]=='editing' for t in s[4])),r['n']-1)
print('successors of the cap: calls before the first edit, middle',st.median(e(r) for _,r in x),', price till then',sum(sum(s[3] for s in r['seq'][:e(r)]) for _,r in x)/1e6,'M')
RULE=re.compile(r'docs/instructions|/open/standalone-tasks/S\d+\.md|builder-report')
rows=[]
for p,r in g['context cap']:
    ed=set()
    for q in (p,r):
        for s in q['seq']:
            for t in s[4]:
                if t[0]=='editing': ed|=set(P.findall(t[2]))
    def f(q,start=0):
        o=C.Counter()
        for i,s in enumerate(q['seq']):
            for t in s[4]:
                ps={x for x in P.findall(t[2]) if not RULE.search(x)}
                if t[1] in('Read','Bash') and t[0]!='editing' and ps and not re.search(r'\bmake ',t[2]):
                    for x in ps: o[x]+=t[3]/3.3/len(ps)*(2+.05*(q['n']-i))
        return o
    a,b=f(p),f(r)
    again={x:v for x,v in b.items() if x in a}
    whole=sum(t[3]/3.3*(2+.05*(r['n']-i)) for i,s in enumerate(r['seq']) for t in s[4] if re.search(r'git (-C \S+ )?(diff|status)',t[2]) )
    h=sum(t[3] for s in r['seq'] for t in s[4] if 'l7r-handoffs' in t[2] and 'cat' in t[2])
    rows.append((p['task'][1],r['price'],sum(again.values()),sum(b.values()),whole,len(again),sum(v for x,v in again.items() if x in ed)))
T=sum(x[1] for x in rows)
print('again',sum(x[2] for x in rows)/1e6,'all by name',sum(x[3] for x in rows)/1e6,'git diff',sum(x[4] for x in rows)/1e6,'of',T/1e6,'again and edited by either',sum(x[6] for x in rows)/1e6)
print('middle again k',st.median(x[2] for x in rows)/1e3,'files',st.median(x[5] for x in rows),'diff',st.median(x[4] for x in rows)/1e3)
