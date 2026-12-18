"""List every builder transcript written since 2026-12-09: path, place (top: headless or sub: an Agent call), brief line."""
import glob,json,os,re,sys,datetime
CUT=datetime.datetime(2026,12,9,tzinfo=datetime.timezone.utc).timestamp()
def first_user(f):
    with open(f) as h:
        for i,l in enumerate(h):
            if i>40: return None
            try:r=json.loads(l)
            except ValueError: continue
            if r.get('type')=='user':
                c=(r.get('message') or {}).get('content')
                return r.get('timestamp'),(c if isinstance(c,str) else json.dumps(c))
for f in sorted(glob.glob('/home/agent/.claude/projects/-diagram*/**/*.jsonl',recursive=True)):
    try:
        if os.stat(f).st_mtime<CUT: continue
        u=first_user(f)
    except FileNotFoundError: continue
    if not u: continue
    m=re.search(r'BUILDER-BRIEF (\S+) (T\S+|r\S+) KIND=(\S+) JOBS=(\S+) TREE=([^\s\\"]+)',u[1])
    if m: print('\t'.join((u[0],'sub' if '/subagents/' in f else 'top',*m.groups(),str(os.stat(f).st_size),f)))
