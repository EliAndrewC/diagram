"""Each hand-in since 2026-12-09 (the pool log's done lines) with its diff by file kind, and the first commit each task line stood open in."""
import json,re,subprocess,os
D=os.path.dirname(os.path.abspath(__file__))
L=[json.loads(l) for l in open('/diagram/.git/builder-pool.log') if l.strip().startswith('{')]
done=[r for r in L if r['utc']>='2026-12-09' and r['event']=='done']
def kind(p):
    if p.startswith(('specs/','docs/records/review-ledger')) or p.endswith('refs.json') or p.endswith('Cargo.lock') or 'guard-messages.tsv' in p: return 'book'
    if p.endswith('.rs'): return 'test' if re.search(r'tests?(/|\.rs)|_tests?\.rs|fixtures',p) else 'src'
    if p.endswith(('.sh','.py','.js','.css','.toml','.mk')) or p=='Makefile': return 'src'
    return 'doc'
with open(D+'/landed.jsonl','w') as o:
    for r in done:
        out=subprocess.run(['git','diff-tree','--no-commit-id','--numstat','-r','-m','--first-parent','--no-renames',r['commit']],capture_output=True,text=True,check=True).stdout
        n={'src':0,'test':0,'doc':0,'book':0}; crates=set(); files=[]
        for l in out.splitlines():
            a,d,p=l.split('\t'); a=int(a) if a!='-' else 0; d=int(d) if d!='-' else 0; k=kind(p); n[k]+=a+d
            if k!='book': files.append(p)
            m=re.match(r'rust/(gate/crates/[^/]+|[^/]+/shared|[^/]+)/',p)
            if m and p.endswith('.rs'): crates.add(m.group(1))
        o.write(json.dumps(dict(r,lines=n,crates=sorted(crates),files=files))+'\n')
first={}
p=subprocess.Popen(['git','log','staging','develop','--since=2026-11-25','--reverse','--format=@%cI','-p','-U0','-m','--first-parent','--','specs/*/tasks.md','specs/*/tasks-*.md'],stdout=subprocess.PIPE,text=True,errors='replace')
t=f=None
for l in p.stdout:
    if l[0]=='@' and l[1]!='@': t=l[1:].strip()
    elif l.startswith('+++ '): m=re.search(r'specs/(\d+)',l); f=m and m.group(1)
    elif f and l.startswith('+- ['):
        m=re.match(r'\+- \[( |x|X)\] (T\d+\w*)\b(.*)',l)
        if m and (f,m.group(2)) not in first: first[f,m.group(2)]=(t,m.group(3)[:1500])
if p.wait(): raise SystemExit('git log failed')
json.dump({' '.join(k):v for k,v in first.items()},open(D+'/opened.json','w'))
print('hand-ins',len(done),'task lines',len(first))
