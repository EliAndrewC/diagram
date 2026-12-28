#!/usr/bin/env python3
"""Minutes each builder session spent on calls that time a program, known by what they run: trial-minutes.py <from> <to> [<task>], UTC.
A trial call is what rust/guard/builders/src/guards/builder_confine_hooks/trial.rs takes for one, its patterns written over here. Calls open
at once are joined. Only the builders of speed-ups are
told, by their task files' `type`; run it from a tree. LIMIT minutes in, the next trial call is the one the hook refuses; what follows it is told as the minutes after."""
import glob,json,os,re,sys
from datetime import datetime
a,b=sys.argv[1:3];one=sys.argv[3] if len(sys.argv)>3 else None;LIMIT=10
T=lambda s:datetime.fromisoformat(s.replace('Z','+00:00')).timestamp()
SLOW=re.compile(r'(?:^|[\n;&|({ ])make (?:-\S+ )*(?:builder-checks|crate-checks|rust-test|builder-done|decide|plan-delta|process-refs|guard-messages)\b')
FORM=re.compile(r'(?m)(?:^|[;&|({])[ \t]*(?:\S*/)?time[ \t]+[^\s=]|\bTIMEFORMAT=|(?:^|[;&|({])[ \t]*hyperfine[ \t]|perf_counter\(')
HERE=re.compile(r'<<-?\s*[\'"]?(\w+)[\'"]?.*?\n\1\b',re.S)
RUN=re.compile(r'(?:(?:^|[;&|({=])|\b(?:bash|sh|python3?|do|then|time)(?:[ \t]+-\S+)*|\btimeout(?:[ \t]+-\S+)*[ \t]+\w+|(?:^|[\s;])\w+=\S*)[ \t]*$')
def runs(body,p):
    return any(RUN.search(body[body.rfind('\n',0,m.start())+1:m.start()]) and re.match(r'$|[\s;&|)]',body[m.end():]) for m in re.finditer(re.escape(p),body))
WROTE=re.compile(r'(?:cat|tee) *>?>? *([^\s;&|<>]+) *<<-? *[\'"]?(\w+)[\'"]?\n(.*?)\n\2\b',re.S)
rows=[];n=0
def speed(task):
    # whether its file's `type` names Speed-up, and not Measurement
    for f in glob.glob(f'specs/*/standalone-tasks/{task}.md')+glob.glob(f'specs/*/features/*/tasks/*/F{task}.md')+glob.glob(f'specs/*/features/*/tasks/F{task}.md'):
        m=re.search(r'^type:(.*)$',open(f).read(),re.M)
        return bool(m) and 'Speed-up' in m[1] and 'Measurement' not in m[1]
    return False
ups=0
for f in glob.glob('/home/agent/.claude/projects/*/*.jsonl'):
    if os.path.getmtime(f)<T(a+':00Z'):continue
    task=None;calls={};timed=set();spans=[];first=None;kind=''
    for line in open(f,errors='replace'):
        try:d=json.loads(line)
        except ValueError:continue
        ts=d.get('timestamp');c=(d.get('message')or{}).get('content')
        if task is None and d.get('type')=='user':
            g=re.search(r'BUILDER-BRIEF (\S+) (\S+) KIND=(\S+)',c if isinstance(c,str) else json.dumps(c) or '')
            if not g or not ts or not a<=ts[:16]<b:break
            task=g[2] if g[1]=='standalone' else g[1]+'.'+g[2];first=ts;kind=g[3];n+=1
        for x in c if isinstance(c,list) else []:
            if not isinstance(x,dict) or not ts:continue
            if x.get('type')=='tool_use':
                cmd=(x.get('input')or{}).get('command')or''
                for m in WROTE.finditer(cmd):
                    if FORM.search(m[3]):timed.add(m[1])
                if FORM.search((x.get('input')or{}).get('content')or''):timed.add(x['input'].get('file_path',''))
                body=re.sub(r"'[^']*'|\"[^\"]*\"",'',HERE.sub('',cmd))
                hit=not SLOW.search(body) and (bool(FORM.search(body)) or any(runs(body,p) for p in timed))
                if hit: calls[x['id']]=(T(ts),body)
            elif x.get('type')=='tool_result' and x.get('tool_use_id') in calls:
                t0,cmd=calls.pop(x['tool_use_id']);spans.append((t0,T(ts),cmd))
    if task and speed(task.split(',')[0]):ups+=1
    if not spans or not speed(task.split(',')[0]):continue
    tot=end=0;at=None;after=0;calls_after=0
    for t0,t1,cmd in sorted(spans):
        if at is None and tot>LIMIT*60: at=t0
        d=max(0,t1-max(t0,end))
        if at is not None: after+=d;calls_after+=1
        tot+=d;end=max(end,t1)
        if one==task:print(datetime.utcfromtimestamp(t0).strftime('%H:%M:%S'),f'{t1-t0:5.0f} s',re.sub(r'\s+',' ',cmd)[:200])
    rows.append((tot/60,after/60,calls_after,task,kind,first[:16]))
rows.sort(reverse=True)
if not one:
    past=[r for r in rows if r[2]]
    print(f'{n} builder sessions begun {a} to {b}, {ups} of them on a speed-up. Of these: {sum(r[0]>=1 for r in rows)} timed for a minute or more, {sum(r[0] for r in rows):.1f} min in all; {len(past)} would be refused a trial call, {sum(r[1] for r in past):.1f} min after it')
    for r in rows[:int(os.environ.get('TOP','25'))]:print('%6.1f min, %5.1f in %2d calls after the refusal  %-10s %s begun %s'%r)
