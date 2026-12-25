# each hold of the replay: is the held task's own commit in the pushed range (handed in, its mark ended), or not (a hold the rule makes)?
import re,subprocess
g=lambda *a:subprocess.run(['git','-C','/diagram',*a],capture_output=True,text=True).stdout
rows=[l.rstrip('\n') for l in open('replay.txt')]
heads=[r.split()[2] for r in rows if re.match(r'\d{4}-',r)]
prev=dict(zip(heads,heads[1:]));cur=None;live=[];n={}
for r in rows:
    if re.match(r'\d{4}-',r): cur=r.split()[2]; day=r[:16]
    m=re.match(r'\s+(\d{3}) (T\w+) (\d+) files: (.*)',r)
    if not m: continue
    rng=(prev[cur]+'..'+cur) if cur in prev else cur
    own=[l for l in g('log','--format=%h %s',rng).splitlines() if re.search(r'\b%s\b.*\b%s\b'%(m[1],m[2]),l[:90])]
    k='handed in' if own else 'not handed in'
    n.setdefault(k,set()).add(cur)
    print(day,cur,m[1],m[2],k,(own or [m[4][:150]])[0][:110])
print({k:len(v) for k,v in n.items()}, 'pushes with a hold not of a handed-in task only')
