exec(open(__file__.replace('by_commit','by_name')).read().split("rr=json.load")[0])
G='/diagram/.git'
o=subprocess.run(['git','-C',G,'log','--format=%x01%h %s','--name-only','--no-renames','-6000','staging','--','rust','scripts','docs','.claude'],capture_output=True,text=True).stdout
by=collections.defaultdict(set); wide=collections.Counter()
ID=re.compile(r'\b(S\d+|\d{3} T\d+[a-z]?)\b')
n=0
for c in o.split('\x01')[1:]:
    head,*names=c.split('\n'); n+=1
    m=re.match(r'\w+ ((?:S\d+|\d{3} T\d+)[^:]*):',head)
    if not m: continue
    ids=ID.findall(m[1]); names=[x for x in names if x]
    for i in ids:
        for f in names: by[f].add(i)
        wide[i]+=len(names)
print('commits',n)
rr=json.load(open('/diagram/.git/l7r-plan-reviews/standalone-tasks.json'))['rule_rounds']
bad=re.compile(r'/(refs|ident)\.json$|/history|CLAUDE\.md$|why\.md$|Cargo\.toml$|^specs/|make-targets|/mod\.rs$|Makefile$|builder-steps.json$')
headid=[set(ID.findall(re.sub(r'(\d{3}) (T\d+(?:, T\d+)+)',lambda m:', '.join(m[1]+' '+t for t in m[2].split(', ')),e[1]))) for e in ents]
tot=0; got=collections.Counter(); sizes=collections.defaultdict(list); seen=set()
for r in rr:
    t=r['task']
    if not r.get('left_out') or t in seen or t not in first: continue
    seen.add(t)
    fs=[f for f in subprocess.run(['git','-C',G,'show','--name-only','--no-renames','--format=',first[t]],capture_output=True,text=True).stdout.split() if not bad.search(f)]
    cnt=collections.Counter(i for f in fs for i in by[f] if i!=t)
    num=lambda i:int(i[1:]) if i[0]=='S' else 0
    want={a['attempt'].replace('F','').replace('.T',' T') for a in r['left_out']}
    line=[]
    for k,sel in {'any':set(cnt),'2+':{i for i,c in cnt.items() if c>=2},'half':{i for i,c in cnt.items() if c>=max(2,len(fs)*.3)}}.items():
        E=[i for i,h in enumerate(headid) if h&sel]
        g=sum(any(w in headid[i] for i in E) for w in want)
        got[k]+=g; sizes[k].append(len(E)); line.append(f'{k} {g}/{len(E)}')
    tot+=len(want); print(t,'want',len(want),'files',len(fs),'; '.join(line))
print(tot,dict(got),{k:(sorted(v)[len(v)//2],max(v)) for k,v in sizes.items()})
