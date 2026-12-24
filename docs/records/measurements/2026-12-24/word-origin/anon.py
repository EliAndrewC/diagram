import subprocess,sys,time
# the peak private (RssAnon) and mapped (RssFile) MB of one command, sampled every 20 ms
p=subprocess.Popen(sys.argv[1:],stdout=subprocess.DEVNULL); a=f=0; t=time.time()
while p.poll() is None:
    try:
        for l in open(f'/proc/{p.pid}/status'):
            if l.startswith('RssAnon'): a=max(a,int(l.split()[1]))
            if l.startswith('RssFile'): f=max(f,int(l.split()[1]))
    except OSError: pass
    time.sleep(.02)
print(f"{' '.join(sys.argv[1:])[:60]}: {time.time()-t:.1f}s private {a/1024:.0f}MB mapped {f/1024:.0f}MB")
