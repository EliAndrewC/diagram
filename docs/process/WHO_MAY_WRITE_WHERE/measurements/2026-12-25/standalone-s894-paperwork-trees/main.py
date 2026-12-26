# S894: the main session's own words and its Agent and Workflow calls. Usage: main.py <out.jsonl>. Read-only.
import json,glob,re,os,sys
root=os.path.expanduser('~/.claude/projects/')
o=open(sys.argv[1],'w')
for f in glob.glob(root+'-diagram/*.jsonl'):
    seen=set()
    for l in open(f,errors='replace'):
        if '"assistant"' not in l: continue
        try:d=json.loads(l)
        except ValueError: continue
        if d.get('type')!='assistant' or d['timestamp']<'2026-12-12': continue
        for i,b in enumerate(d['message'].get('content') or []):
            if b.get('type')=='text': r={'k':'text','x':b['text']}
            elif b.get('type')=='tool_use' and b['name'] in('Agent','Workflow'):
                if b['id'] in seen: continue
                seen.add(b['id']); r={'k':b['name'],'x':b['input'],'id':b['id']}
            else: continue
            r['t']=d['timestamp']; r['f']=os.path.basename(f)[:8]; o.write(json.dumps(r)+'\n')
