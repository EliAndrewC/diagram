# every staging change since A touching a page builders read: does it add bytes past row+1000, or a command the row lacks?
import subprocess,json,re,sys
g=lambda *a:subprocess.run(['git',*a],capture_output=True,text=True).stdout
DIRS=['docs/instructions/builder','scripts/container/builder','docs/instructions/builder-report-format.md','scripts/container/builder-report-format.md','.claude/agents/builder.md']
LISTS=['rust/gate/crates/checks/builder-steps.json','.settings/builder-steps.json','docs/settings/builder-steps.json']
def told(t):return sum(len(l.encode()) for l in t.splitlines(True) if not(l.startswith('<!-- PROCESS: ') and l.rstrip().endswith('-->')))
def rows(c):
    for p in LISTS:
        t=g('show',f'{c}:{p}')
        if t:return {r['step'].rsplit('/',1)[-1]:r for r in json.loads(t)['steps'] if r['step'].startswith('read: ')}
    return {}
n=hit=0
for c in g('log','staging','--first-parent','--no-merges','--since=2026-12-23T22:00Z','--format=%h','--',*DIRS).split():
    n+=1;R=rows(c)
    for f in g('diff','--name-only','-M',c+'^',c,'--',*DIRS).split():
        if not f.endswith('.md'):continue
        now=g('show',f'{c}:{f}');was=g('show',f'{c}^:{f}');r=R.get(f.rsplit('/',1)[-1])
        if now and r and told(now)>r['bytes']+1000 and told(now)>told(was or now):
            hit+=1;print(c,g('log','-1','--format=%cd %s','--date=format:%m-%dT%H:%M',c).strip()[:90],f.rsplit('/',1)[-1],told(was),'->',told(now),'row',r['bytes'])
print(n,'changes to those pages;',hit,'told')
