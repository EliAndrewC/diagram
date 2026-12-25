# The rule of md_links.rs over the tree: each relative link in a tracked .md under docs/ or pool/, and those that lead nowhere;
# then, by top-level folder, the same over every other tracked .md, which the scan does not read.
import re,subprocess,os,collections
L=re.compile(r'\]\(([^)]*)\)'); N=re.compile(r'^(?:/|#|[A-Za-z][A-Za-z0-9+.-]*:)')
c=collections.Counter(); dead=[]
for f in subprocess.run(['git','ls-files','*.md'],capture_output=True,text=True).stdout.split('\n'):
    if not f or not os.path.exists(f): continue
    top=f.split('/')[0] if '/' in f else '(root)'
    c[top,'files']+=1
    for n,l in enumerate(open(f,errors='replace'),1):
        for t in L.findall(l):
            p=t.split('#')[0]
            if not p or N.match(t): continue
            c[top,'links']+=1
            if not os.path.exists(os.path.join(os.path.dirname(f),p)): c[top,'dead']+=1; dead.append((f,n,t))
print('folder','files','relative links','dead',sep='\t')
for t in sorted({k[0] for k in c}): print(t,c[t,'files'],c[t,'links'],c[t,'dead'],sep='\t')
for d in dead:
    if d[0].split('/')[0] in ('docs','pool'): print(*d,sep='\t')
