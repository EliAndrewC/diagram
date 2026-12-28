# One row for each standalone task: filed, first brief, hand-in, what its file said at filing, what it cost.
import subprocess,re,json,sys,collections
R='/diagram/.worktrees/light1'; G='/diagram/.git'
def git(*a): return subprocess.run(['git','-C',R,*a],capture_output=True,text=True).stdout
def utc(s):
    from datetime import datetime,timezone
    return datetime.fromisoformat(s.replace('Z','+00:00')).astimezone(timezone.utc).strftime('%Y-%m-%dT%H:%M:%SZ')
def lines(p):
    for l in open(p,errors='replace'):
        try: yield json.loads(l)
        except ValueError: continue
filed={}
out=git('log','--diff-filter=A','--no-renames','--reverse','--format=C %H %cI','--name-only','--','specs/**/standalone-tasks/S*.md')
h=t=None
for l in out.splitlines():
    if l.startswith('C '): _,h,t=l.split()
    else:
        m=re.search(r'/(S\d+)\.md$',l)
        if m and (m[1] not in filed or utc(t)<filed[m[1]][0]): filed[m[1]]=(utc(t),h,l)
req=''.join(f'{h}:{p}\n' for _,h,p in filed.values())
raw=subprocess.run(['git','-C',R,'cat-file','--batch'],input=req.encode(),capture_output=True).stdout
def blobs(raw):
    i=0
    while i<len(raw):
        j=raw.index(b'\n',i); hd=raw[i:j].split()
        if hd[-1]==b'missing': i=j+1; yield ''; continue
        n=int(hd[2]); yield raw[j+1:j+1+n].decode(errors='replace'); i=j+2+n
def head(t):
    d={}
    m=re.match(r'---\n(.*?)\n---',t,re.S)
    if m:
        for l in m[1].splitlines():
            k,_,v=l.partition(': ')
            d[k]=v
    return d
rows={}
for (s,(t,h,p)),b in zip(filed.items(),blobs(raw)):
    d=head(b); rows[s]=dict(id=s,filed=t,commit=h[:10],**{k:d.get(k) for k in('title','type','kind','bugfix','blocking','detection','benefit','priority','waits-on','research','rule','touches')},text=b)
# the header now, for what was added later
now={}
for p in git('ls-files','specs/open/standalone-tasks/S*.md','specs/closed/standalone-tasks/S*.md').split():
    s=re.search(r'standalone-tasks/(S\d+)\.md$',p)
    if not s: continue
    s=s[1]
    try: d=head(open(f'{R}/{p}').read())
    except OSError: continue
    if s in rows: rows[s]['now_benefit']=d.get('benefit'); rows[s]['now_waits']=d.get('waits-on'); rows[s]['open']='/open/' in p; rows[s]['now_type']=d.get('type')
def ids(det): return re.findall(r'\bS\d+\b',det) if 'standalone' in det else []
prio=[]
for e in lines(f'{G}/builder-pool.log'):
    k=e.get('event')
    for s in ids(e.get('detail','') or ''):
        r=rows.get(s)
        if not r: continue
        if k=='brief':
            r.setdefault('start',e['utc']); r['briefs']=r.get('briefs',0)+1; r.setdefault('light','light' in (e.get('tree')or''))
        if k=='done' and e.get('handed_in'): r['done']=e['utc']
        if k in('withdrawn','moot'): r['withdrawn']=e['utc']
    if k=='priority': prio.append((e['utc'],e.get('list'),e.get('was')))
for e in lines(f'{G}/l7r-events/usage/usage.jsonl'):
    ts=e.get('tasks') or []
    if not isinstance(e.get('minutes'),dict) or not isinstance(e.get('tokens'),dict): continue
    for s in ts:
        s=s.split()[-1]
        if s in rows:
            r=rows[s]; n=len(ts)
            r['min']=r.get('min',0)+e['minutes']['wall']/n; r['tok']=r.get('tok',0)+e['tokens']['total']/n; r['out']=r.get('out',0)+e['tokens']['output']/n
# A task closed with no hand-in line of its own (built inside another, or already built): done as its file was first closed.
h=t=None
for l in git('log','--diff-filter=A','--no-renames','--reverse','--format=C %H %cI','--name-only','--','specs/closed/standalone-tasks/S*.md').splitlines():
    if l.startswith('C '): t=utc(l.split()[2])
    else:
        m=re.search(r'standalone-tasks/(S\d+)\.md$',l)
        if m and m[1] in rows and 'done' not in rows[m[1]] and not rows[m[1]].get('open') and 'start' in rows[m[1]]: rows[m[1]]['done']=t; rows[m[1]]['by']='closed'
json.dump(rows,open('rows.json','w')); json.dump(prio,open('prio.json','w'))
