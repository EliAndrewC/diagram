#!/usr/bin/env python3
"""Minutes each builder session waited on replays over past cases, run or waited on by `tail --pid`, and for a speed-up on its timed trials
too: replay-minutes.py <from> <to>, UTC, from a tree. A call is told as rust/guard/builders/src/guards/builder_confine_hooks/trial.rs tells it, its patterns written over here.
Past 10 minutes the next such call is the one the hook refuses; what follows it is told as the minutes after."""
import glob,json,os,re,sys
from datetime import datetime
a,b=sys.argv[1:3];LIMIT=10
T=lambda s:datetime.fromisoformat(s.replace('Z','+00:00')).timestamp()
SLOW=re.compile(r'(?:^|[\n;&|({ ])make (?:-\S+ )*(?:builder-checks|crate-checks|rust-test|builder-done|decide|plan-delta|process-refs|guard-messages)\b')
FORM=re.compile(r'(?m)(?:^|[;&|({])[ \t]*(?:\S*/)?time[ \t]+[^\s=]|\bTIMEFORMAT=|(?:^|[;&|({])[ \t]*hyperfine[ \t]|perf_counter\(')
HERE=re.compile(r'<<-?\s*[\'"]?(\w+)[\'"]?.*?\n\1\b',re.S)
RUN=re.compile(r'(?:(?:^|[;&|({=])|\b(?:bash|sh|python3?|perl|do|then|time)(?:[ \t]+-\S+)*|\btimeout(?:[ \t]+-\S+)*[ \t]+\w+|(?:^|[\s;])\w+=\S*)[ \t]*$')
WROTE=re.compile(r'(?:cat|tee) *>?>? *([^\s;&|<>]+) *<<-? *[\'"]?(\w+)[\'"]?\n(.*?)\n\2\b',re.S)
WAIT=re.compile(r'\btail\b[^|;&\n]*--pid')
def runs(body,p):
    return any(RUN.search(body[body.rfind('\n',0,m.start())+1:m.start()]) and re.match(r'$|[\s;&|)]',body[m.end():]) for m in re.finditer(re.escape(p),body))
def waits(text,p):
    return bool(WAIT.search(text)) and os.path.basename(p) in re.sub(r'[\[\]\\]','',text)
def kind(task):
    for f in glob.glob(f'specs/*/standalone-tasks/{task}.md')+glob.glob(f'specs/*/features/*/tasks/*/F{task}.md')+glob.glob(f'specs/*/features/*/tasks/F{task}.md'):
        m=re.search(r'^type:(.*)$',open(f).read(),re.M);t=m[1] if m else ''
        return 'none' if 'Measurement' in t else 'trials' if 'Speed-up' in t else 'replays'
    return 'none'
rows=[];n=0;kinds={}
for f in glob.glob('/home/agent/.claude/projects/*/*.jsonl'):
    if os.path.getmtime(f)<T(a+':00Z'):continue
    task=None;calls={};timed=set();replay=set();spans=[]
    for line in open(f,errors='replace'):
        if task and '"tool_use"' not in line and '"tool_result"' not in line:continue
        try:d=json.loads(line)
        except ValueError:continue
        ts=d.get('timestamp');c=(d.get('message')or{}).get('content')
        if task is None and d.get('type')=='user':
            g=re.search(r'BUILDER-BRIEF (\S+) (\S+) KIND=(\S+)',c if isinstance(c,str) else json.dumps(c) or '')
            if not g or not ts or not a<=ts[:16]<b:break
            task=g[2] if g[1]=='standalone' else g[1]+'.'+g[2];n+=1;k=kind(task.split(',')[0]);kinds[k]=kinds.get(k,0)+1;first=ts
        for x in c if isinstance(c,list) else []:
            if not isinstance(x,dict) or not ts:continue
            if x.get('type')=='tool_use':
                i=x.get('input')or{};cmd=i.get('command')or''
                for p,text in [(m[1],m[3]) for m in WROTE.finditer(cmd)]+[(i.get('file_path') or '',i.get('content') or '')]:
                    if p and 'replay' in os.path.basename(p):replay.add(p)
                    elif p and FORM.search(text):timed.add(p)
                text=HERE.sub('',cmd);body=re.sub(r"'[^']*'|\"[^\"]*\"",'',text)
                known=replay|timed if k=='trials' else replay
                hit=not SLOW.search(body) and ((k=='trials' and bool(FORM.search(body))) or waits(text,'replay') or any(runs(body,p) or waits(text,p) for p in known))
                if hit:calls[x['id']]=(T(ts),text)
            elif x.get('type')=='tool_result' and x.get('tool_use_id') in calls:
                t0,cmd=calls.pop(x['tool_use_id']);spans.append((t0,T(ts),cmd))
    if not task or k=='none' or not spans:continue
    tot=end=after=m=0;at=False
    for t0,t1,cmd in sorted(spans):
        at=at or tot>LIMIT*60
        d=max(0,t1-max(t0,end))
        if at:after+=d;m+=1
        tot+=d;end=max(end,t1)
        if len(sys.argv)>3 and sys.argv[3]==task:print(datetime.utcfromtimestamp(t0).strftime('%H:%M:%S'),f'{t1-t0:5.0f} s',re.sub(r'\s+',' ',cmd)[:160])
    rows.append((tot/60,after/60,m,task,k,first[:16]))
rows.sort(reverse=True)
print(f'{n} builder sessions begun {a} to {b}, by what is held: {kinds}')
for k in ('replays','trials'):
    r=[x for x in rows if x[4]==k];p=[x for x in r if x[2]]
    print(f'{k}: {sum(x[0]>=1 for x in r)} sessions waited a minute or more, {sum(x[0] for x in r):.1f} min in all; {len(p)} would be refused a call, {sum(x[1] for x in p):.1f} min after it')
for r in rows[:18]:print('%6.1f min, %5.1f in %2d calls after the refusal  %-10s %s begun %s'%r)
