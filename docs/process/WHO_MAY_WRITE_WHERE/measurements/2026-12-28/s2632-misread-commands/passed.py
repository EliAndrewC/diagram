import json,glob,os,re,time,random
T=json.load(open('/tmp/standalone-s2621-rows.json'))
ref={(e['command']) for e in T}
F=set()
for r in {e['transcript'].split('/projects/')[0]+'/projects' for e in T if '/projects/' in e['transcript']}: F|=set(glob.glob(r+'/**/*.jsonl',recursive=True))
form=re.compile(r'\bcd -(?=[\s;&|)]|$)|\$_\b|\$\{_\}|\\[<>;()|&]|<<')
A=[];B=[];n=0;b=0
t0=time.mktime((2026,12,22,0,0,0,0,0,0))
for f in F:
    try:
        if os.path.getmtime(f)<t0: continue
        h=open(f,errors='replace').read(400000)
    except OSError: continue
    m=re.search(r'BUILDER-BRIEF (\S+) (\S+) .*?TREE=([^\s"\\]+)',h)
    if not m: continue
    b+=1
    t=m[3]; live=t if os.path.isdir(t) else '/diagram/.worktrees/b1'
    sw=lambda s: re.sub(re.escape(t)+r'(?![\w])',live,s)
    for l in open(f,errors='replace'):
        if '"tool_use"' not in l or '"Bash"' not in l: continue
        try:r=json.loads(l)
        except ValueError:continue
        if r.get('timestamp','')<'2026-12-22': continue
        c0=r.get('message',{}).get('content',[])
        for c in c0 if isinstance(c0,list) else []:
            if isinstance(c,dict) and c.get('name')=='Bash':
                cmd=c['input'].get('command','');n+=1
                if cmd in ref or 'BUILDER_CONFINE_OK' in cmd: continue
                row=dict(utc=r['timestamp'],rule='passed',feature=m[1],task=m[2],tree=live,cwd=sw(r.get('cwd',t)),command=sw(cmd))
                (A if form.search(cmd) else B).append(row)
random.seed(1);k=lambda X,n:random.sample(X,min(n,len(X)))
C=[x for x in A if re.search(r'\bcd -(?=[\s;&|)]|$)|\$_\b|\$\{_\}|\\[<>]',x['command'])]
json.dump(C+k(A,6000)+k(B,3000),open('/tmp/standalone-s2632-passed.json','w'))
print('builders',b,'commands',n,'with a form',len(A),'cd -/$_/\\>',len(C))
