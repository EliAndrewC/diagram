# The checks of documents asked again of the landed commits, each against its parent: replay.py <shard> <shards>; reads what landed.py wrote.
import json,subprocess,random,os,sys
K='/diagram/.git/l7r-tmp-kept/builders/standalone-s1808-c'+sys.argv[1]; n=int(sys.argv[1]); N=int(sys.argv[2])
T='/home/agent/.cache/l7r-tools/good.5faa00507d40a435d1216c37c2e54e6f791f93da/l7r-gate'
if not os.path.isdir(K): subprocess.run(['git','clone','-q','--shared','--no-checkout','/diagram/.git',K],check=True)
O=[o for o in json.load(open('/tmp/standalone-s1808-land.json')) if o['sha']]
random.seed(1808); f=[o for o in O if o['st']=='fresh']; random.shuffle(f)
W=[o for o in O if o['st'] in('none','quickred','testred')]+f[:142]
W=sorted(W,key=lambda o:o['t'])[n::N]
for o in W:
    subprocess.run(['git','-C',K,'checkout','-qf','--detach',o['sha']],check=True); subprocess.run(['git','-C',K,'clean','-qfdx'],check=True)
    e=dict(os.environ,L7R_DELTA_BASE=o['parent']); e.pop('GIT_DIR',None)
    r=[]
    for c in (['process-idents','--delta',K],['md-size','--base',o['parent']],['comment-form','--delta',K]):
        p=subprocess.run([T,'check',*c],cwd=K,env=e,capture_output=True,text=True,timeout=300)
        if p.returncode: r.append([c[0],p.returncode,(p.stdout+p.stderr)[-1500:]])
    print(json.dumps(dict(o,red=r)),flush=True)
