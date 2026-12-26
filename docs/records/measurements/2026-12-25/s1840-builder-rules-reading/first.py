# where the time to the first code edit goes, in the builders of hand-ins under ten code lines: calls that read the rule files, against the rest
# reads the list `hand_ins.py` of ../s1831-small-change writes to /tmp
import json,re,glob,os
from datetime import datetime as D
f=lambda s:D.fromisoformat(s.replace('Z','+00:00')).timestamp()
R=[r for r in json.load(open('/tmp/claude-m580.json')) if r['code'] and 0<r['n']<10 and r['m'] is not None]
RULE=re.compile(r'builder/|common(-end)?\.md|fix\.md')
K=['rule','mixed','task','source','think']
TASK=re.compile(r'plan-section|specs/|git (-C \S+ )?(log|status|show)|make (decide|plan-delta|task-)|docs/process|docs/records|l7r-handoffs')
rows=[]
for r in R:
    t=r['tree'].split('/')[-1];A,B=f(r['take']),f(r['utc']);best=None
    for p in glob.glob(f'/home/agent/.claude/projects/-diagram--worktrees-{t}/*.jsonl'):
        if os.path.getmtime(p)<A: continue
        L=[json.loads(l) for l in open(p) if '"timestamp"' in l]
        L=[d for d in L if d.get('type') in('user','assistant')]
        if L and A-30<=f(L[0]['timestamp'])<=B: best=L
    if not best: continue
    # turns: assistant messages grouped by message id; a turn's time = from previous result to its last result
    calls={};prev=f(best[0]['timestamp']);t0=prev;tot={k:0 for k in K};n={k:0 for k in K};gen=run=after=0;was=False;cur=[];ed=None;mid=None;rb=0
    def close(end):
        global prev
    turns=[]
    for d in best:
        ts=f(d['timestamp']);c=d['message']['content'];c=c if isinstance(c,list) else []
        if d['type']=='assistant':
            i=d['message'].get('id')
            if i!=mid: turns.append({'s':prev,'e':ts,'a':ts,'c':[]});mid=i
            turns[-1]['a']=ts
            for b in c:
                if b['type']=='tool_use':
                    s=json.dumps(b['input']);turns[-1]['c'].append((b['name'],s));calls[b['id']]=s
        elif turns:
            turns[-1]['e']=ts
        prev=ts
    for u in turns:
        k=[bool(RULE.search(s)) for _,s in u['c']]
        e=any((nm in('Edit','Write') and re.search(r'\.(rs|sh)"',s)) or (nm=='Bash' and re.search(r'(sed -i|perl -0?p?i|\.write\()',s)) for nm,s in u['c'])
        if e: ed=u['e'];break
        T=[bool(TASK.search(x)) for _,x in u['c']]
        kind='rule' if k and all(k) else 'mixed' if any(k) else 'think' if not k else 'task' if all(T) else 'source'
        gen+=u['a']-u['s'];run+=u['e']-u['a']
        if was: after+=u['e']-u['s']
        was=any(k)
        tot[kind]+=u['e']-u['s'];n[kind]+=1
    if ed: rows.append((r['task'],round((ed-t0)/60,2),{k:round(v) for k,v in tot.items()},n,round(gen),round(run),round(after),B,best))

m=lambda v:sorted(v)[len(v)//2]
q=lambda v,p:sorted(v)[int(p*(len(v)-1))]
print(len(rows),'builders; seconds to the end of the first edit: median',m([x[1]*60 for x in rows]),'p90',q([x[1]*60 for x in rows],.9))
for k in K: print(k,'median s',m([x[2][k] for x in rows]),'sum s',sum(x[2][k] for x in rows),'median turns',m([x[3][k] for x in rows]))
rm=[x[2]['rule']+x[2]['mixed'] for x in rows]
print('turns holding a rule read: median s',m(rm),'p90',q(rm,.9),'max',max(rm),'sum',sum(rm))
print('the model writing: median s',m([x[4] for x in rows]),'sum',sum(x[4] for x in rows),'; tools running: median',m([x[5] for x in rows]),'sum',sum(x[5] for x in rows))
print('the turn after a rule read: median s',m([x[6] for x in rows]))
# tokens: each model call's whole input, to the hand-in, and the rules' part of it (30,786 characters at 3.6 a token, GUESS)
C=[];S=[]
for x in rows:
    seen={}
    for d in x[8]:
        if d['type']=='assistant' and f(d['timestamp'])<=x[7]:
            g=d['message'].get('usage')
            if g: seen[d['message']['id']]=g.get('input_tokens',0)+g.get('cache_read_input_tokens',0)+g.get('cache_creation_input_tokens',0)
    C.append(len(seen));S.append(100*len(seen)*30786/3.6/max(1,sum(seen.values())))
print('model calls to the hand-in: median',m(C),'; the rules share of input tokens, percent: median',round(m(S),1),'p90',round(q(S,.9),1))
print('one turn before the first edit: median s',round(m([(x[4]+x[5])/max(1,sum(x[3].values())) for x in rows]),1))
print('builders whose turns with a rule read passed 30 s:',[x[0] for x,s in zip(rows,rm) if s>30])
