# Each measurement unit the files of docs/process/<IDENT>/ name under docs/records/measurements/, and each kept in a decision's own folder.
import re,subprocess,collections,os
fs=subprocess.run(['git','ls-files','docs/process'],capture_output=True,text=True).stdout.split('\n')
I=re.compile(r'docs/process/([A-Z][A-Z0-9_]+)/')
P=re.compile(r'docs/records/measurements/(\d{4}-\d\d-\d\d/[A-Za-z0-9._-]*[A-Za-z0-9])')
cited=collections.defaultdict(set); own=collections.defaultdict(set)
for f in fs:
    m=I.match(f)
    if not m: continue
    u=re.match(r'measurements/(\d{4}-\d\d-\d\d)/([^/]+)',f[m.end():])
    if u: own['/'.join(u.groups())].add(m[1])
    if '/measurements/' in f or f.endswith('refs.json'): continue
    for x in P.findall(open(f,errors='replace').read()): cited[x].add(m[1])
for u,i in sorted(cited.items()):
    here='present' if os.path.exists('docs/records/measurements/'+u) else 'absent'
    print('records',u,here,','.join(sorted(i)),sep='\t')
for u,i in sorted(own.items()): print('own folder',u,'present',','.join(sorted(i)),sep='\t')
