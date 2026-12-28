from ref import *
import json
def ctx(f):
    o={}
    for l in open(f,errors='replace'):
        if '"usage"' not in l: continue
        try:d=json.loads(l)
        except Exception:continue
        m=d.get('message') or {};u=m.get('usage')
        if u and d.get('type')=='assistant': o[m['id']]=u.get('input_tokens',0)+u.get('cache_read_input_tokens',0)+u.get('cache_creation_input_tokens',0)
    return o
for nm,rs in(('small',small),('all',allr)):
    L=[];peaks=[]
    for r in rs:
        o=ctx(r[2]);peaks.append(max(o.values() or [0]))
        for k,(i,_) in enumerate(r[4]):
            t=r[3][i];hit=[];okc=0
            for n,inp,id in t:
                e,res=r[5].get(id,(0,''))
                m=re.search(r'this one reads (\d+)',res) if e and re.search(r'reads at most \d+ bytes',res) else None
                if m: hit.append(int(m[1]))
            if hit:L.append((o.get(i,0),hit,len(hit)==len(t),len(rs)))
    n=sum(len(x[1]) for x in L)
    peaks.sort();print(nm,'peak ctx p50 p90',peaks[len(peaks)//2],peaks[9*len(peaks)//10],'over 300k',sum(p>300000 for p in peaks))
    for lim in(80e3,100e3,120e3,150e3):
        for bar in(12000,16000,24000,32000):
            f=sum(b<=bar for c,h,_,_ in L if c<lim for b in h); tt=sum(c<lim and all(b<=bar for b in h) for c,h,_,_ in L)
            print(f'  ctx<{lim:.0f} bar {bar}: {f/n:.0%} of refusals gone; turns with a refusal {len(L)/len(rs):.2f} -> {(len(L)-tt)/len(rs):.2f}')
