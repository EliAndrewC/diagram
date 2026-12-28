#!/usr/bin/env python3
"""Minutes the builders of each task waited on what rust/guard/builders/src/guards/builder_confine_hooks/trial.rs counts, its patterns
written over here: task-minutes.py <from> <to> [<task>], UTC, from a tree. A task's builders are taken together; a script is told by what a call wrote or, in
/tmp and l7r-tmp-kept, by what stands there now. Past 10 minutes the next such call is the one the hook refuses; what follows it is told as the minutes after."""
import glob,json,os,re,sys
from datetime import datetime
a,b=(x.rstrip('Z') for x in sys.argv[1:3]);LIMIT=600;ONLY=sys.argv[3] if len(sys.argv)>3 else None
T=lambda s:datetime.fromisoformat(s.replace('Z','+00:00')).timestamp()
SLOW=re.compile(r'(?:^|[\n;&|({ ])make (?:-\S+ )*(?:builder-checks|crate-checks|rust-test|builder-done|decide|plan-delta|process-refs|guard-messages)\b')
TEST=re.compile(r'(?:^|[\n;&|({ ])make (?:-\S+ )*rust-test\b')
CGT=re.compile(r'(?:^|[\n;&|({ ])make (?:-\S+ )*callgrind\b')
FORM=re.compile(r'(?m)(?:^|[;&|({])[ \t]*(?:\S*/)?time[ \t]+[^\s=]|\bTIMEFORMAT=|(?:^|[;&|({])[ \t]*hyperfine[ \t]|perf_counter\(')
HERE=re.compile(r'<<-?\s*[\'"]?(\w+)[\'"]?.*?\n\1\b',re.S)
RUN=re.compile(r'(?:(?:^|[;&|({=])|\b(?:bash|sh|python3?|perl|do|then|time)(?:[ \t]+-\S+)*|\btimeout(?:[ \t]+-\S+)*[ \t]+\w+|(?:^|[\s;])\w+=\S*)[ \t]*$')
WROTE=re.compile(r'(?:cat|tee) *>?>? *([^\s;&|<>]+) *<<-? *[\'"]?(\w+)[\'"]?\n(.*?)\n\2\b',re.S)
WAIT=re.compile(r'\btail\b[^|;&\n]*--pid')
OPT=re.compile(r'opt-level\s*=\s*["\']?[1-3sz]');OUT=re.compile(r'opt-level\s*=\s*["\']?[1-3sz]["\']?(?:\\n|\s)*(?:["\']{1,3}\s*,\s*(?:\'\'|"")|//|/d)');MAN=re.compile(r'[^\s;&|<>\'"]*Cargo\.toml')
SCRIPT=re.compile(r'[^\s;&|<>()=]+\.(?:sh|py|pl)\b');CD=re.compile(r'(?:^|[;&|\n])[ \t]*cd[ \t]+([^\s;&|]+)')
scratch=lambda p:p.startswith('/tmp/') or 'l7r-tmp-kept' in p.split('/')
def runs(body,p):
    return any(RUN.search(body[body.rfind('\n',0,m.start())+1:m.start()]) and re.match(r'$|[\s;&|)]',body[m.end():]) for m in re.finditer(re.escape(p),body))
def waits(text,p): return bool(WAIT.search(text)) and os.path.basename(p) in re.sub(r'[\[\]\\]','',text)
def written(cmd,m,sets):
    line=cmd[:m.start()].split('\n')[-1];part=re.split('[;&|]',line)[-1];w=part.split();rest=cmd[m.end():].lstrip(' \t')
    if ({'cp','mv'}&set(w) and (not rest or rest[0] in '\n;&|')) or ('git' in w and {'checkout','restore'}&set(w)):return False
    l=line.split();i=next((n for n,x in enumerate(l) if x in('sed','perl')),None)
    place=i is not None and any(x[0]=='-' and 'i' in x for x in l[i+1:])
    return sets if sets is not None and (part.rstrip().endswith('>') or place or (part[-1:] in('"',"'") and 'write' in cmd[m.end():])) else None
def kind(task):
    for f in glob.glob(f'specs/*/standalone-tasks/{task}.md')+glob.glob(f'specs/*/features/*/tasks/*/F{task}.md')+glob.glob(f'specs/*/features/*/tasks/F{task}.md'):
        m=re.search(r'^type:(.*)$',open(f).read(),re.M);t=m[1] if m else ''
        return 'none' if 'Measurement' in t else 'trials' if 'Speed-up' in t else 'replays'
    return 'none'
tasks={};n=0
for f in glob.glob('/home/agent/.claude/projects/*/*.jsonl'):
    if os.path.getmtime(f)<T(a+':00Z'):continue
    task=None;calls={};scripts=set();looked=set();raised=False
    for line in open(f,errors='replace'):
        if task and '"tool_use"' not in line and '"tool_result"' not in line:continue
        try:d=json.loads(line)
        except ValueError:continue
        ts=d.get('timestamp');c=(d.get('message')or{}).get('content')
        if task is None and d.get('type')=='user':
            g=re.search(r'BUILDER-BRIEF (\S+) (\S+) KIND=(\S+)',c if isinstance(c,str) else json.dumps(c) or '')
            if not g or not ts or not a<=ts[:16]<b:break
            task=(g[2] if g[1]=='standalone' else g[1]+'.'+g[2]).split(',')[0]
            if ONLY and ONLY!=task:break
            n+=1;k=kind(task);tasks.setdefault(task,(k,[]))
            if k=='none':break
        for x in c if isinstance(c,list) else []:
            if not isinstance(x,dict) or not ts:continue
            if x.get('type')=='tool_use':
                i=x.get('input')or{};cmd=i.get('command')or'';why=None
                def keep(p,t):
                    if p.endswith(('.py','.pl')):timed='perf_counter(' in t;cg=bool(re.search(r'(["\'])--tool=callgrind\1',t))
                    else:own=HERE.sub('',t);timed=FORM.search(own);cg='--tool=callgrind' in own
                    if 'replay' in os.path.basename(p) or cg or (k=='trials' and timed):scripts.add(p)
                for m in WROTE.finditer(cmd):keep(m[1],m[3])
                fp=i.get('file_path') or ''
                if fp:keep(fp,i.get('content') or '')
                if fp.endswith('Cargo.toml'):raised=bool(OPT.search(i.get('new_string')or'')) or (raised and not OPT.search(i.get('old_string')or''))
                sets=not OUT.search(cmd) if OPT.search(cmd) else None;at=cmd.find('rust-test');at=len(cmd) if at<0 else at;now=raised
                for m in MAN.finditer(cmd):
                    to=None if scratch(m[0]) else written(cmd,m,sets)
                    if to is not None:
                        raised=to
                        if m.start()<at:now=to
                text=HERE.sub('',cmd);body=re.sub(r"'[^']*'|\"[^\"]*\"",'',text)
                if now and k=='trials' and TEST.search(body):why='build'
                elif not SLOW.search(body):
                    g=CD.search(body)
                    for m in SCRIPT.finditer(body):
                        p=os.path.join(g[1] if g else '',m[0])
                        if scratch(p) and m[0] not in looked:
                            looked.add(m[0])
                            try:keep(m[0],open(p,errors='replace').read())
                            except OSError:pass
                    if '--tool=callgrind' in body or CGT.search(body) or waits(text,'callgrind'):why='callgrind'
                    elif (k=='trials' and FORM.search(body)) or waits(text,'replay') or any(runs(body,p) or waits(text,p) for p in scripts):why='trial'
                if why:calls[x['id']]=(T(ts),why,text)
            elif x.get('type')=='tool_result' and x.get('tool_use_id') in calls:
                t0,why,cmd=calls.pop(x['tool_use_id']);tasks[task][1].append((t0,T(ts),why,os.path.basename(f)[:8],cmd))
rows=[]
for t,(k,spans) in tasks.items():
    tot=end=after=m=0;by={}
    for t0,t1,why,s,cmd in sorted(spans):
        past=tot>LIMIT;d=max(0,t1-max(t0,end));tot+=d;end=max(end,t1);by[why]=by.get(why,0)+d
        if past:after+=d;m+=1
        if ONLY:print(datetime.utcfromtimestamp(t0).strftime('%m-%d %H:%M:%S'),f'{t1-t0:5.0f} s',s,why,'PAST ' if past else '',re.sub(r'\s+',' ',cmd)[:150])
    if tot:rows.append((tot/60,after/60,m,t,k,len({x[3] for x in spans}),' '.join(f'{w} {v/60:.1f}' for w,v in by.items())))
rows.sort(reverse=True)
kinds=[k for k,_ in tasks.values()]
print(f'{n} builder sessions begun {a} to {b}, {len(tasks)} tasks: '+', '.join(f'{kinds.count(x)} {x}' for x in('trials','replays','none')))
for k in('trials','replays'):
    p=[r for r in rows if r[4]==k and r[2]]
    print(f'{k}: {len(p)} tasks would be refused a call, {sum(r[1] for r in p):.1f} min after it')
for r in rows[:22]:print('%6.1f min, %5.1f in %2d calls after the refusal  %-10s %-8s %d builders  %s'%r)
