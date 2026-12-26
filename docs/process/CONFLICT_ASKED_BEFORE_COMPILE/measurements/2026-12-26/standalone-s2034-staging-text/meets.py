# every meets-staging refusal of the day, its conflicting paths, and every hand-in stop, by transcript
import json,glob,re,collections
out=[]
for f in glob.glob('/home/agent/.claude/projects/-diagram--worktrees-b*/*.jsonl'):
    b=re.search(r'worktrees-(b\d+)',f).group(1)
    for l in open(f,errors='replace'):
        if '2026-12-26T' not in l and '2026-12-25T' not in l: continue
        if 'meets-staging: refused' not in l and 'hand-in: refused by the' not in l and 'hand-in: STOPPED' not in l: continue
        try:r=json.loads(l)
        except ValueError:continue
        c=(r.get('message') or {}).get('content')
        if not isinstance(c,list):continue
        for x in c:
            if x.get('type')!='tool_result':continue
            s=x['content'] if isinstance(x['content'],str) else ''.join(y.get('text','') for y in x['content'])
            for kind,pat in(('meets',r'meets-staging: refused before compiling[^\n]*\n((?:  \S[^\n]*\n)+)'),('refused',r'hand-in: refused by the (first pass|tick)'),('stopped',r'hand-in: STOPPED[^\n]*no rule resolves: ([^\n]*)')):
                for m in re.finditer(pat,s): out.append((r.get('timestamp','')[:19],b,kind,m.group(1)))
seen=set();o=[]
for x in sorted(out):
    k=(x[1],x[2],x[3][:200],x[0][:15])
    if k not in seen:seen.add(k);o.append(x)
json.dump(o,open('/tmp/standalone-s2034-m/meets.json','w'))
def kind(p):
    ps=[re.split(r' \(',q.strip())[0] for q in(p.split('\n') if '\n' in p else p.split('), ')) if q.strip()]
    ps=[q for q in ps if '/' in q]
    return 'code' if any(q.endswith(('.rs','.toml','.sh','.mk','.lock','Makefile')) or q.startswith('rust/') for q in ps) else 'documents'
c=collections.Counter((x[0][:10],x[2],kind(x[3]) if x[2]!='refused' else x[3]) for x in o)
for k,v in sorted(c.items()):print(v,k)
for x in o:
    if x[2]=='meets' and x[0]>'2026-12-26T12':print(x[0][11:],x[1],kind(x[3]),x[3][:230].replace('\n','|'))
