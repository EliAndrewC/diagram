# reads a gperftools CPU profile, names each frame from nm, prints cumulative and self samples by function
import struct,sys,subprocess,bisect,collections,re
b=open(sys.argv[1],'rb').read();B=sys.argv[2]
w=struct.unpack(f'<{len(b)//8}Q',b[:len(b)//8*8]);i=2+w[1];S=[]
while True:
    n,k=w[i],w[i+1];pcs=w[i+2:i+2+k];i+=2+k
    if n==0: break
    S.append((n,pcs))
maps=[]
for l in b[i*8:].decode(errors='replace').splitlines():
    m=re.match(r'\s*([0-9a-f]+)-([0-9a-f]+) (\S+) ([0-9a-f]+) \S+ \d+\s+(\S+)',l)
    if m: maps.append((int(m[1],16),int(m[2],16),int(m[4],16),m[5]))
base=min(a-o for a,_,o,f in maps if f.endswith('l7r-gate') and o==0)
# vaddr = pc - load base for a PIE whose first segment is at 0
syms=[]
for l in subprocess.run(['nm','-C','--defined-only',B],capture_output=True,text=True).stdout.splitlines():
    p=l.split(' ',2)
    if len(p)==3 and p[1] in 'tTwW': syms.append((int(p[0],16),p[2]))
syms.sort();A=[s[0] for s in syms]
def name(pc):
    for a,e,o,f in maps:
        if a<=pc<e:
            if not f.endswith('l7r-gate'): return '['+f.rsplit('/',1)[-1]+']'
            j=bisect.bisect_right(A,pc-base)-1;return re.sub(r'::h[0-9a-f]{16}$','',syms[j][1]) if j>=0 else '?'
    return '?'
T=sum(n for n,_ in S);cum=collections.Counter();self_=collections.Counter()
for n,p in S:
    ns=[name(x-(1 if q else 0)) for q,x in enumerate(p)]
    self_[ns[0]]+=n
    for x in set(ns): cum[x]+=n
print('samples',T)
pat=sys.argv[3] if len(sys.argv)>3 else 'l7r|owed|record'
for k,v in cum.most_common(400):
    if re.search(pat,k) and v>=T*.01: print(f'{v:5} {v/T*100:5.1f}% {k[:150]}')
print('-- self');
for k,v in self_.most_common(14): print(f'{v:5} {v/T*100:5.1f}% {k[:120]}')
