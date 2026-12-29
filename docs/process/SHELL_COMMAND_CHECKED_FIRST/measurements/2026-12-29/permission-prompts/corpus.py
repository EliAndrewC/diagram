import json,os,re,glob
pre=re.compile(r'\brm\b|\brmdir\b|\$\$[{\[(]|\$\\\n|\$\{[^{}\n]*\{|\btime\b')
seen=set();o=open('corpus.jsonl','w');n=0;tot=0
for f in glob.glob(os.path.expanduser('~/.claude/projects/**/*.jsonl'),recursive=True):
    use={}
    for l in open(f,errors='replace'):
        if '"Bash"' in l and '"tool_use"' in l:
            try:c=json.loads(l)['message']['content']
            except: continue
            for b in c if isinstance(c,list) else []:
                if isinstance(b,dict) and b.get('type')=='tool_use' and b.get('name')=='Bash': use[b['id']]=b['input'].get('command','')
        elif use and '"tool_result"' in l:
            try:d=json.loads(l);c=d['message']['content']
            except: continue
            for b in c if isinstance(c,list) else []:
                if isinstance(b,dict) and b.get('tool_use_id') in use:
                    i=b['tool_use_id'];cmd=use.pop(i)
                    if i in seen: continue
                    seen.add(i);tot+=1
                    if not pre.search(cmd): continue
                    t=b.get('content');t=t if isinstance(t,str) else ' '.join(x.get('text','') for x in t or [] if isinstance(x,dict))
                    k='denied' if t.startswith('No one answered this perm') else 'blocked' if ('hook error' in t[:200] or 'BLOCKED' in t[:300]) else 'ran'
                    o.write(json.dumps(dict(k=k,cmd=cmd,ts=d.get('timestamp'),f=f))+'\n');n+=1
print(tot,n)
