import json,sys
exec(open('b.py').read().split("rows=json.load")[0])
from collections import Counter
rows=json.load(open('rows.json'))
clo={}
def under(n):
    if n not in clo:
        clo[n]=set()
        for x in deps.get(n,()):
            if x in deps: clo[n]|={x}|under(x)
    return clo[n]
# state per tree: latest content per crate; process units in time order
state={}; seen={}; out=[]
short=lambda r:r['clone'].split('/')[-1]
for r in sorted(rows,key=lambda r:r['t1']):
    st=state.setdefault(short(r),{})
    us=[x for x in r.get('units') or [] if x['kind'].startswith('lib') and x.get('made',True)]
    for x in us:
        if x.get('content'): st[nz(x['crate'])]=x['content']
    for x in us:
        n=nz(x['crate'])
        if n not in deps: continue
        sig=(n,tuple(sorted((d,st.get(d)) for d in under(n)|{n})))
        pr=[p for p in seen.get(sig,[]) if p[1]!=short(r) or p[2]!=r['t0']]
        out.append((r,x,sig,pr))
        seen.setdefault(sig,[]).append((r['t1'][11:16],short(r),r['t0'],str(x.get('unit')),r['step'],bool(x.get('served')),r.get('make'),tuple(x['features'])))
if __name__=='__main__':
    tot=Counter()
    for r,x,sig,pr in out:
        if short(r)=='check' or r['t0'][11:]<'19:42' : continue
        if x.get('served'): tot['served']+=1; continue
        u=str(x.get('unit')); before=[p for p in pr if p[0]<=r['t0'][11:16]]
        same=[p for p in before if p[3]==u]
        chk=[p for p in same if p[1]=='check']
        k=('step '+r['step'],'same unit built before by '+('check' if chk else 'another task') if same else ('other unit hash before' if before else 'never built with these sources'))
        tot[k]+=1
        if len(sys.argv)>1 and sys.argv[1] in k[1]: print(r['t0'][11:19],short(r),r.get('task'),x['crate'],u[:5],x.get('why','')[-40:],x['features'],[(p[0],p[1],p[3][:5],p[5],p[7]) for p in before][-4:])
    for k,v in tot.most_common(): print(v,k)
