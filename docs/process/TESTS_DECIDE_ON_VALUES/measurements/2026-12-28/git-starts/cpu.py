import subprocess,resource,sys,os,tempfile
c=sys.argv[1]; exe=sys.argv[2]; d='/diagram/.worktrees/b7/rust/gate/crates/'+c
t=tempfile.mkdtemp(prefix='standalone-s2301-cp',dir='/tmp')
env=dict(os.environ,TMPDIR=t,CARGO_MANIFEST_DIR=d,CARGO_PKG_NAME='l7r_gate_'+c,MAKELEVEL='1',MAKEFLAGS='',GIT_CONFIG_COUNT='1',GIT_CONFIG_KEY_0='core.fsync',GIT_CONFIG_VALUE_0='none')
names=[l[:-6] for l in subprocess.run([exe,'--list'],capture_output=True,text=True,cwd=d).stdout.split('\n') if l.endswith(': test')]
def cpu(a):
    r=resource.getrusage(resource.RUSAGE_CHILDREN); b=r.ru_utime+r.ru_stime
    subprocess.run([exe]+a,cwd=d,env=env,stdin=subprocess.DEVNULL,capture_output=True)
    r=resource.getrusage(resource.RUSAGE_CHILDREN); return r.ru_utime+r.ru_stime-b
base=min(cpu(['--exact','no::such']) for _ in range(5))
x=sorted(((cpu(['--exact',n])-base,n) for n in names),reverse=True)
print(c,'base',round(base,3),'sum',round(sum(v for v,_ in x),2),'tests',len(x))
for v,n in x: print(round(v,3),n)
subprocess.run(['rm','-rf',t])
