# S2505: every 2 minutes one fixed compile and one fixed read of files; every 60 s the machine's counters. One JSON line each.
import json,time,os,subprocess,resource,glob
D='/home/agent/.claude/jobs/dee7e504/tmp/arms/'; out=open(D+'probe.jsonl','a',buffering=1)
src=D+'fixed.c'
if not os.path.exists(src):
    open(src,'w').write(''.join(f'int f{i}(int*a,int n){{int s={i};for(int k=0;k<n;k++){{s+=a[k]*{i%7+1};if(s&{i%31+1})s^=a[(k*{i%13+1})%n];}}return s;}}\n' for i in range(600)))
F=sorted(glob.glob(D+'files/*'))
if not F:
    for i in range(200): open(D+f'files/{i:03}','wb').write(os.urandom(1<<20))
    F=sorted(glob.glob(D+'files/*'))
kv=lambda p:{l.split()[0]:int(l.split()[1]) for l in open(p)}
IMG=subprocess.run(['findmnt','-no','SOURCE','/diagram'],capture_output=True,text=True).stdout.strip().split('/')[-1]
def cap():
    try: return int(open('/sys/class/powercap/intel-rapl-mmio:0/constraint_0_power_limit_uw').read())/1e6
    except Exception: return None
def c():
    s=list(map(int,open('/proc/stat').readline().split()[1:9])); m=kv('/sys/fs/cgroup/memory.stat'); u=kv('/sys/fs/cgroup/cpu.stat')
    d=next(l.split() for l in open('/proc/diskstats') if l.split()[2]=='nvme0n1')
    dv={}
    for l in open('/proc/diskstats'):
        f=l.split()
        if f[2] in('nvme0n1',IMG): dv['drive' if f[2]=='nvme0n1' else 'image']=dict(zip(('reads','read_sectors','read_ms','writes','write_sectors','write_ms'),(int(f[i]) for i in(3,5,6,7,9,10))))
    io={l.split()[0]:l.split(None,1)[1].strip() for l in open('/sys/fs/cgroup/io.stat') if ' ' in l.strip()}
    own={k:{l.split()[0]:int(l.split('total=')[1]) for l in open(f'/sys/fs/cgroup/{k}.pressure')} for k in('cpu','io','memory')}
    return dict(disks=dv,own_io=io,own_psi=own,cap_w=cap(),swap=[int(l.split()[1]) for l in open('/proc/vmstat') if l.split()[0] in('pswpin','pswpout')],stat=s,refault=m['workingset_refault_file'],anon=m['anon'],usage=u['usage_usec'],sys=u['system_usec'],rd=int(d[5]),wr=int(d[9]),psi={k:{l.split()[0]:int(l.split('total=')[1]) for l in open('/proc/pressure/'+k)} for k in('cpu','io','memory')})
def spd(): return round(sum(float(l.split(':')[1]) for l in open('/proc/cpuinfo') if 'MHz' in l)/22e3,3)
def rec(**k): out.write(json.dumps({'utc':time.strftime('%Y-%m-%dT%H:%M:%SZ',time.gmtime()),**k})+'\n')
n=0
while time.time()<float(os.environ.get('UNTIL','0')):
    t0=time.time()
    try: held=len(json.loads(subprocess.run(['tail','-n1','/diagram/.git/l7r-events/samples/mem-samples.jsonl'],capture_output=True,text=True).stdout)['held'])
    except Exception: held=None
    rec(kind='count',ghz=spd(),held=held,places=open(os.path.expanduser('~/.cache/l7r-build-slots/compiler-places')).read().strip(),**c())
    if n%2==0:
        a=resource.getrusage(resource.RUSAGE_CHILDREN); t=time.time(); g=spd()
        r=subprocess.run(['gcc','-O2','-c',src,'-o','/dev/null']).returncode; w=time.time()-t; b=resource.getrusage(resource.RUSAGE_CHILDREN)
        rec(kind='compile',wall=round(w,3),cpu=round(b.ru_utime+b.ru_stime-a.ru_utime-a.ru_stime,3),ghz=g,ok=r==0)
        t=time.time(); k=0
        for f in F: k+=len(open(f,'rb').read())
        rec(kind='read',wall=round(time.time()-t,3),mb=k>>20)
    n+=1
    while time.time()-t0<60:
        time.sleep(10); rec(kind='cap',cap_w=cap(),ghz=spd())
