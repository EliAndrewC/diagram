# Crates compiled again at the text they and all below them were last built with, by cargo's reason.
# Run: python3 again.py <common .git dir> <checkout> <since> <until> <out.json>   (UTC). Reads only.
import json,glob,re,sys,tomllib,collections,os
from datetime import datetime
G,TREE,SINCE,UNTIL=sys.argv[1:5]
C=collections.Counter; D=collections.defaultdict
nz=lambda s:s.replace('-','_'); ts=lambda s:datetime.fromisoformat(s.replace('Z','+00:00')).timestamp()
deps={}; dev={}
for root,ds,fs in os.walk(TREE+'/rust'):
    ds[:]=[d for d in ds if d not in('target','.git')]
    if 'Cargo.toml' in fs:
        t=tomllib.load(open(root+'/Cargo.toml','rb'))
        if 'package' not in t: continue
        n=nz(t['package']['name']); f=lambda s:{nz(v.get('package',k) if isinstance(v,dict) else k) for k,v in t.get(s,{}).items()}
        deps[n]=f('dependencies')|f('build-dependencies'); dev[n]=f('dev-dependencies')
memo={}
def under(n):
    if n not in memo:
        memo[n]=set()
        for x in deps.get(n,()):
            if x in deps: memo[n]|={x}|under(x)
    return memo[n]
def below(n,test):
    s=set(under(n))
    if test:
        for x in dev.get(n,()):
            if x in deps: s|={x}|under(x)
    return s-{n}
def root(r,c,n,u,was,text):
    y=u.get('why') or 'NO WHY'
    # another text of it or of what is below it was built here since: an edit made and taken back, or the tree moved and back
    want=dict(text[1]); want[n]=text[0]
    for h in hist[c][was[6]:]:
        if h[1] in want and h[3] and h[3]!=want[h[1]]: return 'other text built between'
    steps=0; here={}
    for x in r['units']: 
        if not 'test' in x['kind']: here.setdefault(nz(x['crate']),x)
    while y.startswith('dep ') and steps<60:
        d=nz(y[4:]); steps+=1
        if d in here: y=here[d].get('why') or 'NO WHY'; continue
        hs=[h for h in hist[c][was[6]:] if h[1]==d and not h[2]]
        if hs: y='earlier run built it: '+(hs[-1][4].split(' ')[0]); break
        return 'dep '+('outside' if d not in deps else 'not in this run')
    y=y if y.startswith(('none','earlier')) else y.split(' ')[0]
    return y+(' (via dep)' if steps else '')
rows={}
for f in glob.glob(G+'/l7r-events/*.jsonl'):
    for l in open(f,errors='replace'):
        if '"units"' not in l or '"Phase"' not in l: continue
        try: r=json.loads(l)
        except ValueError: continue
        if isinstance(r.get('units'),list): r['f']=f; rows[(r['clone'],r['t0'],r['t1'],r['step'],r.get('name'))]=r
rows=sorted(rows.values(),key=lambda r:r['t1'])
state=D(dict); hist=D(list); seen=D(dict); past=D(dict); units=D(dict)
tot=C(); cause=C(); cnt=C(); det=D(C); out=[]
for r in rows:
    tool=r['step']=='tool-build'; b=re.search(r'/(b\d+)$',r['clone']); c=r['clone']  # one history a tree: its tools and its checks compile into one directory (S2068)
    who='tool' if tool else 'builder' if b else 'other:'+r['clone'].split('/')[-1]
    U=[u for u in r['units'] if u.get('secs') is not None]; use=SINCE<=r['t0']<UNTIL
    for u in U:
        if u.get('content'): state[c][nz(u['crate'])]=u['content']
    w=ts(r['t1'])-ts(r['t0']); s=sum(u['secs'] for u in U) or 1
    if use: tot[who]+=w if U else 0
    for u in U:
        n=nz(u['crate']); m=w*u['secs']/s
        if n not in deps: 
            if use: tot[who+' outside']+=m
            continue
        test='test' in u['kind']; key=(n,u['kind'],u.get('profile'))
        text=(u.get('content'),tuple(sorted((d,state[c].get(d)) for d in below(n,test))))
        hs=past[c].setdefault(key,[]); fe=tuple(u.get('features') or ())
        same=[h for h in hs if h[0]==text]; mine=[h for h in same if h[2]==u.get('unit')]
        if use:
            if u.get('served'): tot[who+' served']+=m
            elif same:
                was=(mine or same)[-1]
                if mine:
                    y=root(r,c,n,u,was,text)
                    if y=='other text built between': y='BACK: '+('it was built at the other text too' if [h for h in hs if h[2]==u.get('unit')][-1][0]!=text else 'only what is below it, or its other builds')
                else: y='SECOND COPY: '+('features' if fe!=was[1] else (u.get('why') or 'NO WHY').replace('none: ','').split(' ')[0])
                cause[who,y]+=m; cnt[who,y]+=1; det[who,y][n]+=m
                out.append((m,r,u,was,y,text))
        hist[c].append((len(hist[c]),n,test,u.get('content'),u.get('why') or 'NO WHY',r['t1'],id(r)))
        hs.append((text,fe,u.get('unit'),r['t1'],r.get('run'),r['step'],len(hist[c]),r['code']))
print('lines',sum(SINCE<=r['t0']<UNTIL for r in rows))
for k,v in tot.most_common(): print(f'{v/60:8.1f} {k}')
print('AGAIN',round(sum(cause.values())/60,1))
for k,v in cause.most_common(40): print(f'{v/60:7.1f} {cnt[k]:5}',k,[(a,round(x/60,1)) for a,x in det[k].most_common(3)])
json.dump([(m,{k:r[k] for k in r if k!='units'},u,w,y,t) for m,r,u,w,y,t in out],open(sys.argv[5],'w'))
