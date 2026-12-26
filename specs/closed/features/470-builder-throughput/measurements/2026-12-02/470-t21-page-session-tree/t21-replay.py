"""470 T21: replay of the 201 page-session transcripts (2026-11-03..26) - every write's path against the session's tree, and the
make targets a page session runs. Writes: Edit/Write/NotebookEdit file_path; Bash: redirect, tee, sed -i, cp/mv last arg (absolute
paths only; a relative path lands in the session's cwd, its tree)."""
import json,os,re,sys,glob,collections
sessions=json.load(open(sys.argv[1]))
RED=re.compile(r'(?:^|[^0-9&<>])>>?\s*([\'"]?)(/[^\s;|&\'")]+)')
TEE=re.compile(r'\btee\s+(?:-a\s+)?([\'"]?)(/[^\s;|&\'")]+)')
SEDI=re.compile(r'\bsed\s+-i\S*\s.*?(/[^\s;|&\'")]+)\s*(?:$|[;|&])')
CPMV=re.compile(r'\b(?:cp|mv|install)\s+(?:-\S+\s+)*\S+\s+(/[^\s;|&\'")]+)')
MAKE=re.compile(r'\bmake\s+(?:-\S+\s+)*([a-z][a-z0-9-]*)')
def cls(p,tree):
    rp=os.path.normpath(p)
    if rp.startswith(tree.rstrip('/')+'/') or rp==tree: return 'own tree'
    for pre,name in [('/tmp/claude-','scratch'),('/tmp/l7r-check','check scratch'),('/dev/','dev'),('/tmp/','other /tmp'),
                     ('/diagram/.specify/','mirror .specify'),('/diagram/.clones/','another clone'),('/diagram/.worktrees/','a worktree'),
                     ('/diagram/','the mirror /diagram'),('/host-l7r-repo/','host repo'),('/home/agent/','home')]:
        if rp.startswith(pre): return name
    return 'elsewhere'
writes=collections.Counter(); calls=collections.Counter(); makes=collections.Counter(); outside=[]
nsub=0; agent_ids=0; firstrow=collections.Counter()
for m,f,tree in sessions:
    files=[(f,'main')]+[(s,'sub') for s in glob.glob(f[:-6]+'/subagents/*.jsonl')]
    nsub+=len(files)-1
    for path,who in files:
        first=True
        for line in open(path,errors='replace'):
            try: r=json.loads(line)
            except Exception: continue
            if who=='main' and first and r.get('type')=='user':
                c=r['message']['content']; t=c if isinstance(c,str) else (c[0].get('text','') if c else '')
                firstrow['BUILDER-BRIEF' in t]+=1; first=False
            if r.get('type')!='assistant': continue
            for b in r.get('message',{}).get('content',[]) or []:
                if not isinstance(b,dict) or b.get('type')!='tool_use': continue
                n=b['name']; i=b.get('input',{}); calls[(who,n)]+=1
                ps=[]
                if n in('Edit','Write','NotebookEdit','MultiEdit'):
                    ps=[i.get('file_path') or i.get('notebook_path') or '']
                elif n=='Bash':
                    c=i.get('command','')
                    for mk in MAKE.findall(c): makes[mk]+=1
                    for rx in (RED,TEE):
                        ps+= [x[1] for x in rx.findall(c)]
                    ps+=SEDI.findall(c)+CPMV.findall(c)
                for p in ps:
                    if not p: continue
                    k=cls(p,tree); writes[(who,n if n!='Bash' else 'Bash',k)]+=1
                    if k not in('own tree','scratch','check scratch','dev'): outside.append((who,n,k,p,os.path.basename(f)))
print('sessions',len(sessions),'subagent transcripts',nsub)
print('first user row holds a BUILDER-BRIEF marker:',dict(firstrow))
print('\nwrites by (who, tool, place):')
for k,v in sorted(writes.items(),key=lambda x:-x[1]): print(f'  {v:6d}  {k}')
tot=sum(writes.values()); out=len(outside); print(f'\ntotal writes {tot}; outside tree/scratch/check/dev: {out}')
oc=collections.Counter((w,k,os.path.dirname(p)[:70]) for w,n,k,p,_ in outside)
for k,v in oc.most_common(25): print(f'  {v:5d}  {k}')
print('\nmake targets (top 40):')
for k,v in makes.most_common(40): print(f'  {v:6d}  {k}')
print('\ntool calls main/sub:',sum(v for (w,_),v in calls.items() if w=='main'),sum(v for (w,_),v in calls.items() if w=='sub'))
print('\nsamples, outside and not /tmp:')
seen=collections.Counter()
for w,n,k,p,f in outside:
    if k=='other /tmp': continue
    if seen[(k,os.path.dirname(p))]<2: print(' ',w,n,k,p[:90],f[:8]); seen[(k,os.path.dirname(p))]+=1
sess_tmp=collections.Counter(f for w,n,k,p,f in outside if k=='other /tmp')
print('\nsessions writing other /tmp:',len(sess_tmp),'of',len(sessions))
tmpdir=collections.defaultdict(set)
for w,n,k,p,f in outside:
    if k=='other /tmp':
        parts=p.split('/'); d='/'.join(parts[:3]) if len(parts)>3 else p
        tmpdir[d].add(f)
shared={d:s for d,s in tmpdir.items() if len(s)>1}
print('\n/tmp top-level names written:',len(tmpdir),'; written by more than one session:',len(shared))
for d,s in sorted(shared.items(),key=lambda x:-len(x[1]))[:12]: print(f'  {len(s):3d} sessions  {d}')
# same-day reuse: sessions sharing a name on the same day
import time
mt={os.path.basename(f):m for m,f,_ in sessions}
sameday=sum(1 for d,s in shared.items() if len({time.strftime('%Y-%m-%d',time.gmtime(mt[x])) for x in s})<len(s))
print('names shared by two sessions the same day:',sameday)
