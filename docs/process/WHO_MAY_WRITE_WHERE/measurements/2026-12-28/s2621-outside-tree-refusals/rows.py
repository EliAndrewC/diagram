import json,glob,os,re,collections,tarfile
rows=[]
d=os.path.expanduser('~/.claude/guard-log/')
RULES=('outside-tree','builder-confine-ok','brief-grant','BUILDER_CONFINE_OK-no-reason')
def take(t):
    if b'builder-confine' not in t: return
    try:e=json.loads(t)
    except ValueError:return
    if isinstance(e,dict) and e.get('guard')=='builder-confine' and e.get('rule') in RULES and e.get('session')!='unknown': rows.append(e)
for f in glob.glob(d+'*.json'): take(open(f,'rb').read())
for day in range(20,29):
    p=f'{d}archive/2026-12-{day}.tar.gz'
    if os.path.exists(p):
        with tarfile.open(p) as t:
            for m in t:
                if m.isfile(): take(t.extractfile(m).read())
rows.sort(key=lambda e:e['utc']); json.dump(rows,open('/tmp/standalone-s2621-rows.json','w'))
print(len(rows)); [print(*k,v) for k,v in sorted(collections.Counter((e['utc'][:10],e['rule']) for e in rows).items())]
for e in rows:
    if e['rule']=='outside-tree' and e['utc']>='2026-12-23': print(e['utc'][5:16],e['cwd'].split('/')[-1],e['tool'][:4],'|',e['detail'][:230])
