import json,glob,os,re,sys
exec(open('/tmp/501-t58-w/list.py').read().split("c=collections")[0])
P=os.path.expanduser('~/.claude/projects/')
idx=[]
for p in glob.glob(P+'-diagram*/**/*.jsonl',recursive=True):
    if not os.path.exists(p): continue
    first=None;txt=''
    with open(p,errors='replace') as f:
        for i,l in enumerate(f):
            if i>12: break
            try:v=json.loads(l)
            except: continue
            if first is None and v.get('timestamp'): first=T(v['timestamp'])
            if v.get('type')=='user': txt+=json.dumps(v.get('message'))
    if first and 'BUILDER-BRIEF' in txt: idx.append((first,p,txt))
json.dump(idx,open('/tmp/501-t58-w/idx.json','w'))
print(len(idx))
import collections
c=collections.Counter()
for r,vs in R.items():
    b=[v for v in vs if v['event']=='brief']
    if not b: continue
    t=T(b[0]['utc']); hit=[p for f,p,x in idx if re.search(r'\b'+r+r'\b',x[:9000]) or (0<=f-T(b[-1]['utc'])<600 and b[-1]['tree'] in x)]
    c[len(hit)]+=1
    if int(r[1:])>675: print(r,hit)
print(c)
