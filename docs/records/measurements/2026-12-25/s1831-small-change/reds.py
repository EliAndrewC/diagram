# every refusal, red, review and review reply of the twelve small changes, in order
import json,re,glob,sys
J=[('S1769','b7','1cd514a7'),('T29','b12','ff476ce1'),('S1770','b4','730d907e'),('S1728','b7','f433ad9e'),('S1588','b1','a979b7f3'),('S1606','b1','2322600c'),('S1650','b3','9755592d'),('S1554','b3','30be78b2'),('S1182','light3','ff1fcdf2'),('S1069','b10','7eb9a4c2'),('S107','b4','e083c73f'),('S13','b5','f3f8d874')]
from datetime import datetime as D
f=lambda s:D.fromisoformat(s.replace('Z','+00:00')).timestamp()
want=sys.argv[1:]
for w,t,sid in J:
    if want and w not in want: continue
    p=glob.glob(f'/home/agent/.claude/projects/-diagram--worktrees-{t}/{sid}*.jsonl')
    print('=====',w,p)
    if not p: continue
    calls={};t0=None
    for l in open(p[0]):
        d=json.loads(l)
        if d.get('type') not in('user','assistant'): continue
        ts=f(d['timestamp']); t0=t0 or ts; m=(ts-t0)/60
        c=d['message']['content']; c=c if isinstance(c,list) else [{'type':'text','text':c}]
        for b in c:
            if b['type']=='tool_use': calls[b['id']]=(b['name'],json.dumps(b['input']),ts)
            elif b['type']=='tool_result':
                n,i,s0=calls.get(b['tool_use_id'],('','',ts)); s=b.get('content'); s=s if isinstance(s,str) else ''.join(x.get('text','') for x in (s or []))
                mk=re.findall(r'make ([a-z-]+)',i); mk=[x for x in mk if x in('builder-checks','rust-test','decide','plan-delta','builder-done','guard-messages','wait-reply','task-add')]
                bad=(b.get('is_error') and 'builder-confine' not in s) or bool(re.search(r'make: \*\*\*|decide: refused|plan-delta: refused|builder-done: refused',s))
                if n=='Agent' or mk or b.get('is_error') or bad:
                    k=[x for x in re.split(r'\n',s) if re.search(r'BLOCKED|: refused|FAILED|panicked|^error|^ *- \w|CLEAR,|VERDICT|handed in to',x)]
                    print(f'{m:5.1f} (+{(ts-s0)/60:.1f}) {n} {",".join(dict.fromkeys(mk))} {"RED" if bad else "ok"} | '+' // '.join(x[:230] for x in k[:6]))
            elif b['type']=='text' and d['type']=='user' and 'task-notification' in b['text']:
                print(f'{m:5.1f} NOTE '+re.sub(r'\s+',' ',re.search(r'<result>(.*)',b['text'],re.S).group(1) if '<result>' in b['text'] else b['text'])[:700])
