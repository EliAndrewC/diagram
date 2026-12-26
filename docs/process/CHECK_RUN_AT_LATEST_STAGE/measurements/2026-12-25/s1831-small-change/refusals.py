# over every builder transcript since 2026-12-25T05Z: builder-checks reds by cause, plan-delta refusals naming only other files
import json,re,glob,os,collections
from datetime import datetime as D
f=lambda s:D.fromisoformat(s.replace('Z','+00:00')).timestamp()
S=f('2026-12-25T05:00:00Z'); N=collections.Counter(); mins=collections.Counter(); builders=0; ex=collections.defaultdict(list); who=collections.defaultdict(set)
for p in glob.glob('/home/agent/.claude/projects/-diagram--worktrees-*/*.jsonl'):
    if os.path.getmtime(p)<S: continue
    calls={};task=None;pend=None
    for l in open(p):
        if '"timestamp"' not in l: continue
        d=json.loads(l)
        if d.get('type') not in('user','assistant') or f(d['timestamp'])<S: continue
        c=d['message']['content']; c=c if isinstance(c,list) else [{'type':'text','text':c}]
        for b in c:
            if b['type']=='text' and not task:
                m=re.match(r'BUILDER-BRIEF (?:standalone )?(.{4,12}?) KIND',b['text'])
                if m: task=m.group(1);builders+=1
            if b['type']=='tool_use': calls[b['id']]=(json.dumps(b['input']),f(d['timestamp']))
            if b['type']=='tool_result' and task:
                s=b.get('content'); s=s if isinstance(s,str) else ''.join(x.get('text','') for x in (s or []))
                i,t0=calls.get(b['tool_use_id'],('',0)); now=f(d['timestamp'])
                def hit(k,extra=''):
                    N[k]+=1; who[k].add(p); ex[k].append((task,d['timestamp'][5:16],extra))
                if 'hand-in has no green to confirm' in s and 'make builder-checks' in i:
                    paths=re.search(r'run them again:\n((?:  .*\n)+)',s); paths=[x.strip() for x in paths.group(1).split('\n') if x.strip()] if paths else []
                    hit('moved-while-running: '+('docs/specs only' if paths and all(re.match(r'(specs|docs)/',x) for x in paths) else 'code or cut'),' '.join(paths)[:90])
                if re.search(r'builder-done: refused|hand-in: refused',s) and 'no green make builder-checks' in s: hit('hand-in: no green')
                if re.search(r'(^|\n)hand-in: refused by the tick',s): hit('hand-in: tick',re.sub(r'\s+',' ',s[s.find('tick: refused'):][:160]))
                m=re.search(r'plan-delta: refused, no bundle written - (\d+) finding(.*)',s,re.S)
                if m:
                    names=set(re.findall(r'^  (?:\S*/)?(?:F\d+\.)?([ST]\d+)\.md:\d+',m.group(2),re.M)); own=task.split()[-1]
                    hit('plan-delta refused: '+('others only' if names and own not in names else 'own among them' if own in names else 'no file named'),m.group(1))
                if 'decide: refused' in s: hit('decide refused')
print('builders',builders)
for k,n in sorted(N.items()): print(n,'in',len(who[k]),'builders',k,ex[k][-4:])
