import subprocess as sp,os,tempfile,time,shutil
X=os.path.expanduser('~/.cache/l7r-sccache/0.23.0/sccache');D=tempfile.mkdtemp(prefix='standalone-s2151-sc.',dir='/tmp')
def thr(p):return [l.split()[1] for l in open(f'/proc/{p}/status') if l.startswith('Threads')][0]
for c in('0-21','0-3','0,1','0'):
    u=f'{D}/{len(c)}{c[-1]}';e=dict(os.environ,SCCACHE_DIR=u+'c',SCCACHE_SERVER_UDS=u,SCCACHE_IDLE_TIMEOUT='30')
    r=sp.run(['taskset','-c',c,X,'--start-server'],env=e,capture_output=True,text=True)
    for p in sp.run(['pgrep','-x','sccache'],capture_output=True,text=True).stdout.split():
        try:
            if ('SCCACHE_SERVER_UDS='+u).encode() in open(f'/proc/{p}/environ','rb').read().split(b'\0'):print('sccache server, cores',c,'threads',thr(p))
        except OSError:pass
    sp.run([X,'--stop-server'],env=e,capture_output=True)
for n,a,e in(('sort',['sort'],{}),('sort --parallel=1',['sort','--parallel=1'],{}),('RAYON_NUM_THREADS=1 sort',['sort'],{'RAYON_NUM_THREADS':'1'}),('RAYON_NUM_THREADS=2 sort',['sort'],{'RAYON_NUM_THREADS':'2'})):
    p=sp.Popen(a,stdin=sp.PIPE,stdout=sp.DEVNULL,env=dict(os.environ,**e));p.stdin.write(b'b\na\n'*200000);p.stdin.flush();print(n,'threads',thr(p.pid));p.stdin.close();p.wait()
shutil.rmtree(D,ignore_errors=True)
