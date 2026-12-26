# each tree build of a tip's own key among the gate's programs and the guard: was that tip's shared build kept when the tree began?
exec(open('/tmp/501-t73-join.py').read().split("print('\\nBY PROGRAM")[0].replace('print(','(lambda *a,**k:None)('))
tip3={}
sh={}
for n in range(6):
    for l in open(f'/tmp/501-t73-keys.{n}'):
        s,b,k=l.split(); sh.setdefault((b,k),[]).append(s); tip3[s,b]=k
kept={}
for a in asks:
    if a[4] in('built','served','waited') and 'l7r-tools' in a[1]: kept.setdefault((a[2],a[3]),P(a[0]))
R=C.Counter();RM=C.Counter();rows=[]
for a in asks:
    if a[4] not in('built','unkept') or 'l7r-tools' in a[1] or not(a[2].startswith('l7r-g') or a[2]=='l7r-rust'): continue
    t=P(a[0]); ks=[s for s in sh.get((a[2],a[3]),[]) if s in tips]
    if not ks or min(tips[s] for s in ks)>t: continue
    m=[p for p in ph if p[0]==a[1] and p[1]==a[2] and abs(p[3]-t)<40]
    t0=m[0][2] if m else t; mins=(t-t0)/60
    shared='l7r-gate' if a[2].startswith('l7r-gate') else a[2]
    w=[kept.get((shared,tip3.get((s,shared)))) for s in ks]; w=[x for x in w if x]
    c='kept before the build began' if w and min(w)<=t0 else 'kept later' if w else 'never kept'
    R[c]+=1;RM[c]+=mins; rows.append((a[0],a[1].split('/')[-1],a[2],round(mins,1),c,round((t0-min(tips[s] for s in ks))/60,1)))
import sys
for c in R: sys.stdout.write(f'{c}\t{R[c]}\t{RM[c]:.0f} min\n')
for r in rows: sys.stdout.write('\t'.join(map(str,r))+'\n')
