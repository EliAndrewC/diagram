# the round arbiter's passes over plan reviews since 2026-12-09: wall and tokens from the kept transcripts
import glob,json,os,re,datetime as dt
from statistics import median
iso=lambda t:dt.datetime.fromisoformat(t[:19]).timestamp()
W=[];T=[];n=0
for m in glob.glob(os.path.expanduser('~/.claude/projects/-diagram*/**/subagents/**/*.meta.json'),recursive=True):
    try:
        if 'round-arbiter' not in open(m).read(): continue
        f=m[:-len('.meta.json')]+'.jsonl'; ts=[];use={};first=''
        for l in open(f,errors='replace'):
            x=json.loads(l)
            if x.get('timestamp'): ts.append(iso(x['timestamp']))
            if x.get('type')=='user' and not first: first=json.dumps(x['message'].get('content'))
            if x.get('type')=='assistant':
                u=x['message'].get('usage') or {}; use[x['message'].get('id')]=sum(u.get(k) or 0 for k in ('input_tokens','cache_creation_input_tokens','cache_read_input_tokens','output_tokens'))
    except (OSError,ValueError): continue
    n+=1
    if '|plan:' in first or 'plan review' in first.lower() or 'plan-' in first: W.append(max(ts)-min(ts)); T.append(sum(use.values())/1e6)
print('arbiter transcripts',n,'over a plan review',len(W))
if W: print('median s',median(W),'h',sum(W)/3600,'M tokens',sum(T))
