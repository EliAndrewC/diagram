# the rule of dispatch/model/mends.rs asked of the week's repairs, beside what mended each
import io,contextlib,re,json,os
buf=io.StringIO()
with contextlib.redirect_stdout(buf):exec(open(__file__.rsplit('/',1)[0]+'/repairs.py').read())
truth={l.split()[0]:l.split()[2] for l in buf.getvalue().split('\n') if l.startswith('r')}
def rule(r):
    x=reps[r];p=str(x['attempt']).split()[0]
    if not os.path.exists(p):return None
    t=open(p,errors='replace').read();f=[]
    for l in t.split('\n'):
        if l.startswith('rust-checks: AGAIN '):
            try:v=json.loads(l[19:])
            except:continue
            if v.get('failed'):f.append(v['crate'])
    if not f:return False
    for l in t.split('\n'):
        if 'could not compile' in l or('make: *** [' in l and ': rust-test]' not in l):return False
        if l.startswith('rust-checks: test FAILED on ') and l[28:].strip() not in f:return False
    for e in x['ejected']:
        for q in git('show','--name-only','--format=',e).split('\n'):
            m=re.match(r'(.*)/src/',q)
            if m and m[1] in f and not re.search('/tests/|tests.rs|testkit|fixture',q):return False
    return True
R={r:rule(r) for r in runs}
later=[r for r in runs if int(r[1:])>=724]  # the reruns' lines are written since r724
for g in('test/paper','code','none'):
    s=[r for r in later if truth.get(r)==g];y=[r for r in s if R[r]]
    print(g,len(s),'read as tests',len(y),y,f'{sum(P[r] for r in y)/1e6:.2f} M')
a=[r for r in runs if truth.get(r)=='test/paper'];q=sorted(P[r]/1e3 for r in a if P[r]);print('middle',q[len(q)//2],len(q),'before',[r for r in runs if R[r] and r not in later])
