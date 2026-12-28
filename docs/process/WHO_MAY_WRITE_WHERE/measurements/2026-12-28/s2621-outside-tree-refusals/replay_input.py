import json,re,os
out=[];bad=0
for e in json.load(open('/tmp/standalone-s2621-rows.json')):
    if e['tool']!='Bash' or not e['rule'].startswith(('outside','builder-confine-ok')): continue
    m=None
    try:
        with open(e['transcript'],errors='replace') as f:
            m=re.search(r'BUILDER-BRIEF (\S+) (\S+) .*?TREE=([^\s"\\]+)',f.read(400000))
    except OSError: pass
    m2=m
    if not m: bad+=1; continue
    t=m[3]; live=t if os.path.isdir(t) else '/diagram/.worktrees/b1'
    sw=lambda s: re.sub(re.escape(t)+r'(?![\w])',live,s)
    out.append(dict(utc=e['utc'],rule=e['rule'],feature=m[1],task=m[2],tree=live,cwd=sw(e['cwd']),command=sw(e['command'])))
json.dump(out,open('/tmp/standalone-s2621-replay.json','w')); print(len(out),'no brief',bad)
