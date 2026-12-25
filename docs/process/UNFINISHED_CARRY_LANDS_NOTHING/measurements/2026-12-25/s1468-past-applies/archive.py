import json,subprocess,re,collections
G=['git','-C','/diagram/.worktrees/light4']
def ents(rev,d):
    s=subprocess.run(G+['show',f'{rev}:{d}/index.json'],capture_output=True,text=True)
    if s.returncode:return None
    c=collections.Counter()
    def walk(x,ctx=''):
        if isinstance(x,dict):
            if 'heading' in x or 'title' in x: c[(ctx,x.get('heading') or x.get('title'))]+=1
            for k,v in x.items():walk(v,k if not re.match(r'\d',k) else ctx)
        elif isinstance(x,list):
            for v in x:
                if isinstance(v,str):c[(ctx,v)]+=1
                else:walk(v,ctx)
    walk(json.loads(s.stdout));return c
n=lost=dbl=0;shape=None
for l in open('/tmp/standalone-s1468-c6.jsonl'):
    r=json.loads(l)
    if r['fb'] or not r['p'].endswith('archive/index.json'):continue
    d=r['p'][:-11];e=[ents(r[k],d) for k in('parent','base','commit','R')]
    if None in e:continue
    p,o,x,f=e;n+=1
    m=[k for k in set(o)|set(x) if f[k]==0 and not str(k[1]).endswith('.md')]
    b=[k for k in f if f[k]>max(p[k],o[k],x[k],1) and not str(k[1]).endswith('.md')]
    if m:lost+=1;print('LOST',r['task'],d,r['R'][:9],m[:3])
    if b:dbl+=1;print('DBL',r['task'],d,r['R'][:9],b[:3])
    shape=list(f.items())[:3]
print(n,lost,dbl,shape)
