import re,glob,subprocess,sys,os,json,collections
R=subprocess.run(['git','rev-parse','--show-toplevel'],capture_output=True,text=True).stdout.strip()
W=re.compile(r'[\w./-]*[\w-]\.(?:rs|sh|py|mk|md|toml|json|yaml|yml)\b')
ents=[]
def toks(t): return {w.lstrip('./') for w in W.findall(t)}
for f in glob.glob(R+'/docs/process/*/history.md')+glob.glob(R+'/docs/process/*/history/*.md'):
    ident=f.split('/docs/process/')[1].split('/')[0]
    for e in re.split(r'(?m)^(?=## )',open(f).read()):
        if not e.startswith('## '): continue
        flat=e.replace('\n',' '); T=toks(flat); M=set()
        for d in re.findall(r'`?((?:docs/process/[A-Z_]+/)?measurements/[\w./-]+)/',flat):
            d=d if d.startswith('docs') else f'docs/process/{ident}/{d}'
            if os.path.isdir(R+'/'+d): M|={os.path.basename(x) for x in glob.glob(R+'/'+d+'/*')}
        ents.append((ident,e.split('\n')[0],T,M))
GEN={'mod.rs','tests.rs','lib.rs','main.rs','results.md','CLAUDE.md','history.md','why.md','refs.json','ident.json','Cargo.toml','Makefile','README.md','output.txt'}
log=subprocess.run(['git','-C','/diagram/.git','log','--format=%h %s','-1500','staging','develop'],capture_output=True,text=True).stdout.split('\n')
first={}
for l in log:
    m=re.match(r'(\w+) (S\d+|F?\d+ T\d+):',l)
    if m: first.setdefault(m[2],m[1])
rr=json.load(open('/diagram/.git/l7r-plan-reviews/standalone-tasks.json'))['rule_rounds']
tot=coll=0; seen=set(); sizes=collections.defaultdict(list); got=collections.Counter()
for r in rr:
    if not r.get('left_out') or r['task'] in seen or r['task'] not in first: continue
    seen.add(r['task'])
    fs=subprocess.run(['git','-C','/diagram/.git','show','--name-only','--no-renames','--format=',first[r['task']]],capture_output=True,text=True).stdout.split()
    fs=[f for f in fs if not f.startswith('specs/') and os.path.basename(f) not in GEN and '/history/' not in f]
    base={os.path.basename(f) for f in fs}
    S={}
    S['path']=[e for e in ents if any(f in e[2] for f in fs)]
    S['base']=[e for e in ents if any(os.path.basename(t) in base for t in e[2])]
    S['base+m']=[e for e in ents if any(os.path.basename(t) in base for t in e[2]) or (e[3]&base)]
    scr={b for b in base if b.endswith(('.py','.sh'))}
    S['path+scr']=[e for e in ents if any(f in e[2] for f in fs) or any(os.path.basename(t) in scr for t in e[2]) or e[3]&scr]
    want=[a['attempt'] for a in r['left_out']]
    tot+=len(want)
    line=[]
    for k,v in S.items():
        g=[w for w in want if any(re.search(r'\b'+re.escape(w)+r'\b',e[1]) for e in v)]
        got[k]+=len(g); sizes[k].append(len(v)); line.append(f'{k} {len(g)}/{len(v)}')
    print(r['task'],'want',len(want),'files',len(fs),'; '.join(line))
print(tot,dict(got),{k:(sorted(v)[len(v)//2],max(v)) for k,v in sizes.items()},len(ents))
