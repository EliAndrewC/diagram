# The commit's ledger-owed notices and the prompt's ARBITER OWED lines by day in ~/.claude/projects, and how many differ from the one before in their transcript
import json,glob,re,collections,os
F='2026-12-21'
tot=collections.Counter();left=collections.Counter();seen={}
for f in glob.glob(os.path.expanduser('~/.claude/projects/**/*.jsonl'),recursive=True):
    last={}
    for l in open(f,errors='replace'):
        for name,pat in (('ledger',r'ledger-owed: (?:the passes of|\d+ check pass)'),('arbiter',r'ARBITER OWED - rule each')):
            if '"attachment"' not in l or not re.search(pat,l):continue
            try:r=json.loads(l)
            except: continue
            if r.get('type')!='attachment':continue
            day=r.get('timestamp','')[:10]
            if day<F:continue
            t=json.dumps(r['attachment'],ensure_ascii=False)
            if name=='ledger':
                m=re.search(r'ledger-owed: (\d+) check pass',t);k=m and m.group(1)
            else:
                m=re.search(r'MANIFEST:\\n\s+(.*?)(\\n|")',t);k=m and re.sub(r' \(\d+[dhm]\)','',m.group(1))
            tot[name,day]+=1
            if k and last.get(name)!=k:left[name,day]+=1
            last[name]=k
for k in sorted(tot):print(k,tot[k],left[k])
