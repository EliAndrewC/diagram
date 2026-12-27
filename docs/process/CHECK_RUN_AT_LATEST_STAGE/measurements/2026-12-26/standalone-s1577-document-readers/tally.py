import re,glob,collections,os,datetime
root='/diagram/.worktrees/b3/rust/'
c=collections.defaultdict(set)
logs=[f for f in glob.glob('/diagram/.git/l7r-lane/attempts/check-*.log') if re.search(r'check-\d+\.log$',f)]
cut=datetime.datetime(2026,12,12).timestamp()
logs=[f for f in logs if os.path.getmtime(f)>=cut]
for f in logs:
    for m in re.finditer(r"thread '([^']+)' panicked at ([^:\s]+):",open(f,errors='replace').read()):
        c[m[1]].add((re.search(r'check-(\d+)',f)[1]))
print(len(logs),'logs')
rd=re.compile(r'CARGO_MANIFEST_DIR|toplevel\(\)|\btop\(\)')
src={}
import subprocess
out=subprocess.run(['grep','-rlE',r'CARGO_MANIFEST_DIR|toplevel\(\)|\btop\(\)',root+'gate',root+'guard','--include=*.rs'],capture_output=True,text=True).stdout.split()
names=set()
for p in out:
    t=open(p).read()
    for m in re.finditer(r'fn (\w+)\([^{]*\{(.*?)\n(?:    )?\}',t,re.S):
        if rd.search(m[2]): names.add(m[1])
for k,v in sorted(c.items(),key=lambda x:-len(x[1])):
    n=k.split('::')[-1]
    if n in names: print(len(v),k,sorted(v)[:8])
