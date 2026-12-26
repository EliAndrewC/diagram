# two spinning processes on ONE core, each its own session (its own autogroup): the CPU share the second gets of the first's
import os,time,sys
def spin(core,nice,group,secs):
    r,w=os.pipe(); p=os.fork()
    if p==0:
        os.setsid(); os.sched_setaffinity(0,{core}); os.nice(max(0,nice-os.getpriority(os.PRIO_PROCESS,0)))
        time.sleep(.3)
        ok='-'
        if group:
            for _ in range(20):
                try: open('/proc/self/autogroup','w').write(str(group)); ok='set'; break
                except OSError as e: ok=str(e.errno); time.sleep(.12)
        t=open('/proc/self/autogroup').read().strip()
        time.sleep(max(0,START-time.time())); end=START+secs; c0=time.process_time()
        while time.time()<end: pass
        os.write(w,f"{time.process_time()-c0:.2f}|{t} ({ok}) nice {os.getpriority(os.PRIO_PROCESS,0)}".encode()); os._exit(0)
    os.close(w); return r,p
core=int(sys.argv[1])
for name,A,B in [('level',(5,0),(5,0)),('group only: 0 v 10',(5,0),(5,10)),('process only: 5 v 10',(5,0),(10,0)),('both, as T37',(5,0),(10,10)),('process 5 v 15',(5,0),(15,0)),('process 5 v 19',(5,0),(19,0))]:
    for rep in range(2):
        START=time.time()+3.5
        x=[spin(core,*q,6) for q in(A,B)]; o=[os.read(r,200).decode() for r,p in x]; [os.waitpid(p,0) for r,p in x]
        s=[float(v.split('|')[0]) for v in o]; print(f"{name:22} first {s[0]:.2f}s second {s[1]:.2f}s ratio {s[0]/max(s[1],.01):.1f} | {o[1].split('|')[1]}",flush=True)
