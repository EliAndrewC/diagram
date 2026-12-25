import json,re,collections,subprocess,sys,tempfile,importlib.util
s=importlib.util.spec_from_file_location('t','/tmp/standalone-s1468-tally.py');t=importlib.util.module_from_spec(s);s.loader.exec_module(t)
G=['git','-C','/diagram/.worktrees/light4']
kids=collections.defaultdict(list);bysub=collections.defaultdict(list)
import datetime
for l in subprocess.run(G+['log','--all','--format=%H\x01%P\x01%s\x01%ct'],capture_output=True,text=True,errors='replace').stdout.splitlines():
    h,p,sub=l.rsplit('\x01',1)[0].split('\x01',2);ct=int(l.rsplit('\x01',1)[1]);bysub[sub[:40]].append((ct,h))
    if p: kids[p.split()[0]].append((h,sub))
cat=subprocess.Popen(G+['cat-file','--batch'],stdin=subprocess.PIPE,stdout=subprocess.PIPE)
def blob(rev,path):
    cat.stdin.write(f'{rev}:{path}\n'.encode());cat.stdin.flush()
    h=cat.stdout.readline().decode()
    if h.rstrip().endswith('missing') or ' ' not in h: return None
    n=int(h.split()[2]);d=cat.stdout.read(n);cat.stdout.read(1)
    return d.decode('utf8','replace')
def tree(rev,d):
    return subprocess.run(G+['grep','-h','-I','',rev,'--',d],capture_output=True,text=True,errors='replace').stdout
def hunks(ours,base,theirs):
    with tempfile.TemporaryDirectory() as D:
        for n,x in zip('obc',(ours,base,theirs)):
            with open(f'{D}/{n}','w') as f: f.write(x or '')
        m=subprocess.run(['git','merge-file','-p','--diff3',f'{D}/o',f'{D}/b',f'{D}/c'],capture_output=True,text=True,errors='replace').stdout
    add=chg=0
    for h in re.findall(r'^\|{7}[^\n]*\n(.*?)^={7}$',m,re.S|re.M):
        if h.strip():chg+=1
        else:add+=1
    return add,chg
C=collections.Counter
def norm(l,k):
    l=l.strip()
    if k=='tasks':l=re.sub(r'^- \[[ xX]\]','- [ ]',l)
    return l
def subst(l):return len(l)>=20
want=set(sys.argv[2:])
out=open(sys.argv[1],'w')
stat=collections.defaultdict(C);pairs=set();land=C();dd=C()
for r in t.seen.values():
    ks=[(p,('plan' if t.kind(p)=='md' and p.startswith('specs/') and '/plan/' in p else 'tasks' if t.kind(p)=='md' and '/tasks/' in p else t.kind(p))) for p in sorted({q for v in r['conflicts'].values() for q in v})]
    ks=[(p,k) for p,k in ks if (k in want) or (not want and k not in('tasks','plan','archive','ledger','review-record','keyed'))]
    if not ks:continue
    task=(r.get('task') or '').split(',')[0]
    cs=subprocess.run(G+['log','-1','--format=%s',r['commit']],capture_output=True,text=True).stdout.strip()
    R=[h for h,sub in kids[r['base']] if h!=r['commit'] and ((cs and sub[:40]==cs[:40]))]
    fb=False
    if not R and cs:
        t0=datetime.datetime.fromisoformat(r['t'].replace('Z','+00:00')).timestamp()
        L=sorted(x for x in bysub[cs[:40]] if x[0]>=t0-5 and x[0]<t0+86400 and x[1]!=r['commit'])
        if L: R=[L[0][1]];fb=True
    cache={}
    for p,k in ks:
        S=stat[k]
        if not R: S['no result commit']+=1;continue
        P,B,X=(blob(r[a],p) for a in('parent','base','commit'))
        F=blob(R[0],p)
        if B is None or X is None: S['a side has no file']+=1;continue
        if F is None: S['gone in result']+=1;continue
        a,c=hunks(B,P,X)
        if a+c==0 and k in('plan','tasks','md','rs'): pass
        m=lambda s:C(norm(l,k) for l in (s or '').splitlines() if subst(norm(l,k)))
        mp,mb,mx,mf=map(m,(P,B,X,F))
        miss=[l for l in (mb-mp)|(mx-mp) if mf[l]==0]
        if miss and p.startswith('specs/'):
            d='/'.join(p.split('/')[:4 if p.startswith('specs/open/features') else 2])
            if d not in cache:cache[d]=m(tree(R[0],d))
            miss=[l for l in miss if cache[d][l]==0]
        dbl=[l for l in mf if mf[l]>=2 and mf[l]>max(mp[l],mb[l],mx[l]) and (k not in('plan','tasks') or re.match(r'(#+ |- \[ \] [TS]?\w+)',l))]
        back=[l for l in mp if (mb[l]==0 or mx[l]==0) and mf[l]>0]
        ty='chg' if c else 'add' if a else 'nohunk'
        S['cases']+=1;land[(k,'chg' if c else 'add')]+=(not fb);dd[r['t'][:10]]+=0;pairs.add((task,p,k,'chg' if c else 'add'));S['later']+=fb;S[ty]+=1
        for n,v in(('miss',miss),('dbl',dbl),('back',back)):
            if v:S[n]+=1
        if miss or dbl or back: out.write(json.dumps(dict(fb=fb,k=k,p=p,ty=ty,t=r['t'],task=task,parent=r['parent'],base=r['base'],commit=r['commit'],R=R[0],nm=len(miss),nd=len(dbl),nb=len(back),miss=[('T' if l in mx else 'O')+l for l in miss[:10]],dbl=dbl[:10],back=back[:10]))+'\n')
for k,v in stat.items():print(k,dict(v))

print(C((k,ty) for _,_,k,ty in pairs))

print('LANDED',sorted(land.items()))
