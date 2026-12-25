# Each source file under rust/ and scripts/, tests aside, that names a settings record in a line of code, and whether it asks
# l7r_base::settings::missing; then each commit that moved or deleted a record.
import re,subprocess
R=('switches.json','step-back.json','builder-policy.txt')
def git(*a): return subprocess.run(['git',*a],capture_output=True,text=True).stdout
print('file','records named','asks missing',sep='\t')
for f in git('ls-files','rust','scripts').split('\n'):
    if not f.endswith(('.rs','.sh')) or re.search(r'/(tests|testkit)(/|\.rs)',f): continue
    t=open(f,errors='replace').read(); t=re.split(r'\n#\[cfg\(test\)\]\nmod \w+ \{',t)[0]
    code='\n'.join(l for l in t.split('\n') if not re.match(r'\s*(//|#)',l))
    n=[r for r in R if 'docs/settings/'+r in code]
    asks='settings::missing(' in code
    if n or asks: print(f,','.join(n) or 'by a constant','yes' if asks else 'no',sep='\t')
print('\nmoved or deleted')
P=[d+r for d in ('docs/settings/','dev/') for r in R]
print(git('log','--diff-filter=DR','-M','--name-status','--format=%h %ad','--date=short','--',*P).strip())
