import subprocess,sys,resource,time,os
# usage: m.py label cmd... ; seconds, peak MB, MB read from disk (/proc io read_bytes of the child via cgroup-free rusage inblock)
label=sys.argv[1]; t=time.time(); 
p=subprocess.Popen(sys.argv[2:],stdout=open(f'/tmp/pickaxe-m/{label}.out','w')); 
try: p.wait(timeout=900)
except subprocess.TimeoutExpired: p.kill(); p.wait(); label+=' TIMEOUT'
r=resource.getrusage(resource.RUSAGE_CHILDREN)
print(f"{label}: {time.time()-t:.1f}s cpu {r.ru_utime+r.ru_stime:.1f}s peak {r.ru_maxrss/1024:.0f}MB read {r.ru_inblock*512/1e6:.0f}MB",flush=True)
