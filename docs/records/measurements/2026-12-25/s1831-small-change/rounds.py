# every hand-in under ten code lines: review dispatches, BLOCKED replies, and code edits after the first BLOCKED
import json,re,glob
from datetime import datetime as D
f=lambda s:D.fromisoformat(s.replace('Z','+00:00')).timestamp()
R=[r for r in json.load(open('/tmp/claude-m580.json')) if r['code'] and 0<r['n']<10 and r['m'] is not None]
tot=0;bl=0;chg=0
for r in sorted(R,key=lambda r:r['utc']):
    t=r['tree'].split('/')[-1]; A,B=f(r['take']),f(r['utc'])
    ag=[];blocked=[];edits=[];ref=0;clear=0
    for p in glob.glob(f'/home/agent/.claude/projects/-diagram--worktrees-{t}/*.jsonl'):
        import os
        if os.path.getmtime(p)<A: continue
        seen=set()
        for l in open(p):
            if '"timestamp"' not in l: continue
            d=json.loads(l)
            if d.get('type') not in('user','assistant'): continue
            ts=f(d['timestamp'])
            if not A<=ts<=B+120: continue
            c=d['message']['content']; c=c if isinstance(c,list) else [{'type':'text','text':c}]
            for b in c:
                if b['type']=='tool_use':
                    i=json.dumps(b['input'])
                    if b['name']=='Agent' and 'spec-fidelity' in i: ag.append((ts-A)/60)
                    if b['name'] in('Edit','Write') and re.search(r'\.(rs|sh)"',i) or b['name']=='Bash' and re.search(r'(sed -i|perl -0?p?i|python3 |cat >)[^|]*\.(rs|sh)\b',i): edits.append(ts)
                elif b['type'] in('tool_result','text') and d['type']=='user':
                    s=b.get('text') or b.get('content') or ''; s=s if isinstance(s,str) else ''.join(x.get('text','') for x in s)
                    ref+=len(re.findall(r'^(?:decide|plan-delta): refused',s,re.M))
                    if 'BUILDER-BRIEF' in s: continue
                    if re.search(r'^\W*(Verdict: ?\W*)?BLOCKED\b(?! \()',s,re.M): blocked.append(ts)
    tot+=1
    first=min(blocked) if blocked else None
    after=[e for e in edits if first and e>first]
    bl+=bool(blocked);chg+=bool(after)
    print(r['utc'][5:16],r['task'][:14],r['n'],round(r['m'],1),'dispatches',[round(x,1) for x in ag],'blocked',len(blocked),'code edits after',len(after),'form refusals',ref,r['kind'])
print(tot,bl,chg)
