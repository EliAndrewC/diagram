# the commands behind the calls, from the transcripts: id -> command, start, end, result text
import json,glob,os
ids={};sids=set()
for day in ('22','23','24'):
    for l in open(f'/tmp/511-t56-day{day}.jsonl'):
        d=json.loads(l)
        if d['ev']=='PreToolUse' and ({d.get('make')}|set(d.get('makes',[])))&{'record-owed','apply-edits'}:
            ids[d['id']]=dict(day=day,make=d.get('make'),makes=d.get('makes'),t=d['t']);sids.add(d['sid'])
P=os.path.expanduser('~/.claude/projects/')
fs=[f for s in sids for f in glob.glob(P+'*/'+s+'.jsonl')+glob.glob(P+'*/'+s+'/**/*.jsonl',recursive=True)]
print(len(sids),'sessions',len(fs),'files')
for f in fs:
    try: fh=open(f,errors='replace')
    except OSError: continue
    open_ids=set()
    for l in fh:
        if 'toolu_' not in l or ('record-owed' not in l and 'apply-edits' not in l and not(open_ids and any(i in l for i in open_ids))): continue
        try:d=json.loads(l)
        except ValueError: continue
        c=(d.get('message') or {}).get('content')
        if not isinstance(c,list): continue
        for b in c:
            if not isinstance(b,dict): continue
            if b.get('type')=='tool_use' and b['id'] in ids:
                ids[b['id']].update(cmd=b['input'].get('command'),cwd=d.get('cwd'),ts=d.get('timestamp')); open_ids.add(b['id'])
            if b.get('type')=='tool_result' and b.get('tool_use_id') in ids:
                x=b.get('content'); x=x if isinstance(x,str) else ' '.join(y.get('text','') for y in x or [] if isinstance(y,dict))
                ids[b['tool_use_id']].update(out=x,te=d.get('timestamp')); open_ids.discard(b['tool_use_id'])
json.dump(ids,open('/tmp/511-t56-cmds.json','w'))
print(len(ids),sum('cmd' in v for v in ids.values()))
