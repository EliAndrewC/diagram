# Each saved measurement of the repository with the folder it stands in and the decisions whose files name it, from the repository's root.
import re,subprocess,collections
def tracked(*at): return subprocess.run(['git','ls-files',*at],capture_output=True,text=True).stdout.splitlines()
U=re.compile(r'(docs/process/[A-Z][A-Z0-9_]+|docs/records|specs/.*?)/measurements/(\d{4}-\d\d-\d\d/[^/]+)')
I=re.compile(r'docs/process/([A-Z][A-Z0-9_]+)/')
N=re.compile(r'measurements/(\d{4}-\d\d-\d\d/[A-Za-z0-9._-]*[A-Za-z0-9])')
units=set(m.groups() for m in map(U.match,tracked('docs','specs')) if m)
cited=collections.defaultdict(set)
for f in tracked('docs/process'):
    m=I.match(f)
    if not m or '/measurements/' in f or f.endswith('refs.json'): continue
    for x in N.findall(open(f,errors='replace').read()): cited[x].add(m[1])
for home,u in sorted(units): print(home,u,','.join(sorted(cited[u])) or 'none',sep='\t')
