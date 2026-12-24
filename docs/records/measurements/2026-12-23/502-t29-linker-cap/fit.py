import json,glob,sys
import numpy as np
S='/diagram/.git/l7r-events/samples/'
rows={}
for f in glob.glob(S+'mem-samples*.jsonl'):
    for l in open(f):
        try: r=json.loads(l); u=r['shared']['used']; rows[r['utc']]=(u/2**30,r['rustc'],len(r.get('held') or []))
        except Exception: pass
ts=sorted(rows)
print(len(ts),ts[0],ts[-1])
def fit(a,b,name):
    k=[t for t in ts if a<=t<b]
    if len(k)<100: return print(name,'n',len(k))
    u,r,h=(np.array(x,float) for x in zip(*[rows[t] for t in k]))
    c1=np.linalg.lstsq(np.c_[np.ones(len(u)),r],u,rcond=None)[0]
    c=np.linalg.lstsq(np.c_[np.ones(len(u)),r,h],u,rcond=None)[0]
    z=u[r==0]
    p=lambda x,q: float(np.percentile(x,q)) if len(x) else float('nan')
    print(f"{name}: n={len(k)} used={c1[0]:.2f}+{c1[1]:.3f}*rustc | with trees {c[0]:.2f}+{c[1]:.3f}*rustc+{c[2]:.3f}*trees (mean trees {h.mean():.1f}, mean rustc {r.mean():.1f}) | rustc0 n={len(z)} p50={p(z,50):.2f} p90={p(z,90):.2f} | rustc>=7 p50={p(u[r>=7],50):.2f} p99={p(u[r>=7],99):.2f}")
days=sorted({t[:10] for t in ts})
for d in days: fit(d,d+'~',d)
fit('2026-12-23T00:00','2026-12-23T11:54','23rd before T26 whole on develop')
fit('2026-12-23T12:30','2026-12-24','since T26 on develop')
fit('2026-12-23T18:00','2026-12-24','last ~3h')
