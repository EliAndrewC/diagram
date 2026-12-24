import os,sys,time,subprocess,glob,threading,random
# replay.py <reps>: every kept link run again, WIDE at once (the 8 tokens' rustc), of which cap link at a time; cold: inputs dropped from the page cache first
W='/tmp/502-t29-m'; WIDE=8
links=[]
for d in sorted(glob.glob(W+'/stash/l.*')):
    a=open(d+'/args','rb').read().decode().split('\0')[:-1]
    if '-o' in a and '-shared' not in a: 
        a[a.index('-o')+1]=W+'/out/'+os.path.basename(d); links.append((a,d))
os.makedirs(W+'/out',exist_ok=True)
def files():
    s=set()
    for a,d in links: s.update(x for x in a if x.startswith('/') and '/out/' not in x and os.path.isfile(x))
    return s
F=files()
def drop():
    os.sync()
    for f in F:
        fd=os.open(f,os.O_RDONLY); os.posix_fadvise(fd,0,0,os.POSIX_FADV_DONTNEED); os.close(fd)
def warm():
    for f in F: open(f,'rb').read()
def psi():
    return int([l for l in open('/proc/pressure/io') if l.startswith('full')][0].split('total=')[1])
def mem(pids,out,stop):
    while not stop.is_set():
        n=a=f=0
        for p in os.listdir('/proc'):
            if not p.isdigit(): continue
            try:
                if open(f'/proc/{p}/comm').read().strip()!='rust-lld' : continue
                if b'502-t29-m/out' not in open(f'/proc/{p}/cmdline','rb').read(): continue
                st=dict(l.split(':',1) for l in open(f'/proc/{p}/status'))
                n+=1;a+=int(st['RssAnon'].split()[0]);f+=int(st['RssFile'].split()[0])
            except (OSError,KeyError,ValueError): pass
        out.append((n,a,f)); time.sleep(0.05)
def run(cap,cold):
    for f in glob.glob(W+'/out/*'): os.unlink(f)
    (drop if cold else warm)()
    sem=threading.Semaphore(cap or 99); q=list(links); lock=threading.Lock(); bad=[]
    def w():
        while True:
            with lock:
                if not q: return
                a,_=q.pop()
            with sem:
                if subprocess.run(['/usr/bin/cc']+a,stdout=subprocess.DEVNULL,stderr=subprocess.DEVNULL).returncode: bad.append(1)
    out=[];stop=threading.Event();m=threading.Thread(target=mem,args=(None,out,stop));m.start()
    p=psi();t=time.time();ts=[threading.Thread(target=w) for _ in range(WIDE)]
    [x.start() for x in ts];[x.join() for x in ts];e=time.time()-t;p=psi()-p;stop.set();m.join()
    print(f"cap={cap} {'cold' if cold else 'warm'} links={len(links)} wall={e:.2f} iofull={p/1e6/e*100:.0f}% open_max={max(o[0] for o in out)} anon_peak={max(o[1] for o in out)//1024} file_peak={max(o[2] for o in out)//1024} bad={len(bad)} load={os.getloadavg()[0]:.0f}",flush=True)
print(len(links),'links',sum(os.path.getsize(f) for f in F)>>20,'MiB of inputs')
for r in range(int(sys.argv[1])):
    order=[(c,k) for c in (0,2,3,4) for k in (True,False)]; random.seed(r); random.shuffle(order)
    for c,k in order: run(c,k)
