# The threads of the program that asks the cache and compiles (SCCACHE_CLIENT_SIDE), by TOKIO_WORKER_THREADS.
import subprocess as sp,os,tempfile,shutil,time,glob
X=os.path.expanduser('~/.cache/l7r-sccache/0.23.0/sccache');D=tempfile.mkdtemp(prefix='standalone-s2265-c.',dir='/tmp')
R=sp.run(['rustup','which','rustc'],capture_output=True,text=True).stdout.strip() or shutil.which('rustc')
open(D+'/a.rs','w').write('\n'.join(f'pub fn f{i}(a:&[u64])->Vec<String>{{a.iter().map(|x|format!("{{}}-{i}",x+{i})).collect()}}' for i in range(1500)))
E=dict(os.environ,SCCACHE_DIR=D+'/c',SCCACHE_SERVER_UDS=D+'/s',SCCACHE_IDLE_TIMEOUT='120',SCCACHE_CLIENT_SIDE='1')
sp.run([X,'--start-server'],env=E,capture_output=True)
for v in (None,'1','2','4'):
  for again in ('miss','hit'):
    e=dict(E); 
    if v:e['TOKIO_WORKER_THREADS']=v
    o=f'{D}/o{v}{again}';os.mkdir(o);t=time.time()
    p=sp.Popen([X,R,'--crate-name','a','--crate-type','lib','--emit=metadata,link','-C','opt-level=0','-C',f'metadata=m{v}','--out-dir',o,D+'/a.rs'],env=e,stdout=sp.DEVNULL,stderr=sp.PIPE,cwd=D);seen=[]
    while p.poll() is None:
      try:seen.append(int([l.split()[1] for l in open(f'/proc/{p.pid}/status') if l.startswith('Threads')][0]))
      except(OSError,IndexError):pass
      try:p.wait(.01)
      except sp.TimeoutExpired:pass
    print('TOKIO_WORKER_THREADS',v,again,'rc',p.returncode,'s %.2f'%(time.time()-t),'threads most',max(seen or[0]),'middle',sorted(seen)[len(seen)//2] if seen else 0,flush=True)
sp.run([X,'--stop-server'],env=E,capture_output=True);shutil.rmtree(D,ignore_errors=True)
