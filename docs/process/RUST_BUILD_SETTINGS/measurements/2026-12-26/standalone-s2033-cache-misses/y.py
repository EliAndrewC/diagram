import zipfile,glob,os,datetime,collections,json,re
D='/home/agent/.cache/l7r-sccache/cache'
ent=[]
for p in glob.glob(D+'/?/?/*'):
    if not os.path.exists(p):continue
    st=os.stat(p);t=datetime.datetime.fromtimestamp(st.st_mtime,datetime.timezone.utc).isoformat()[:19]
    if t<'2026-12-26T17:10':continue
    z=zipfile.ZipFile(p);m={i.filename:i for i in z.infolist()}
    r=[f for f in m if f.endswith('.rmeta')]
    if not r:continue
    raw=z.read('stderr') if 'stderr' in m else b''
    try:
        import subprocess
        s=subprocess.run(['zstd','-dcq'],input=raw,capture_output=True).stdout.decode(errors='replace')
    except FileNotFoundError: s=raw.decode(errors='replace')
    w=re.search(r'worktrees/(\w+)/|(/tmp/[^/"]+)|(/diagram/rust)',s)
    ent.append((t[11:],os.path.basename(p),r[0],m[r[0]].CRC,(w and next(g for g in w.groups() if g)) or s[:80]))
ent.sort();json.dump(ent,open('ent.json','w'))
by=collections.defaultdict(list)
for e in ent:by[(e[2],e[3])].append(e)
H=collections.Counter();N=collections.Counter();ex=[]
for v in by.values():
    N[v[0][0][:2]]+=1
    for e in v[1:]:
        N[e[0][:2]]+=1;H[(e[0][:2])]+=1
        ex.append((e[0],e[4],e[2][3:-6][:30],'first',v[0][0],v[0][4]))
print('stored',dict(N),'same bytes, second key',dict(sorted(H.items())))
P=collections.Counter((x[0][:4],x[1],x[5]) for x in ex)
for k,n in sorted(P.items()):print(k,n)
print('=====')
T=lambda s:int(s[:2])*3600+int(s[3:5])*60+int(s[6:8])
short_=lambda w:re.sub(r'.*(cargo-target|worktrees|builders)/([^/"]+).*',r'\2',w)
c=collections.Counter()
for v in by.values():
    for i,e in enumerate(v[1:],1):
        if e[0]<'19:00':continue
        g=T(e[0])-T(v[i-1][0]);print(e[0],short_(e[4]),e[2][3:-6],'before:',[(q[0],short_(q[4])) for q in v[:i]][-3:],'gap s',g)
