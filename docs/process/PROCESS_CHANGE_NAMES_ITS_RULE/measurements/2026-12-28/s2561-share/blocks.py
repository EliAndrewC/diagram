# the rows a lot would have passed over whose block asks more of the work (S2565 left them out), and every row rule-check blocked. usage: blocks.py more|sonnet|count
import json,glob,hashlib,collections,sys
def drawn(of,i): return int(hashlib.sha256(f'lot 2022: {of} {i}'.encode()).hexdigest()[:12],16)%5==0
T=collections.defaultdict(list)
for f in glob.glob('/diagram/.git/l7r-plan-reviews/*.json'):
    try:r=json.load(open(f))
    except Exception: continue
    of=f.split('/')[-1].split('-')[0]
    for x in r.get('rule_rounds') or []: T[(of,x['task'])].append(x)
def pr(k,x):
    print('\n##',*k,x['reviewed'],x.get('by'),'|',x['rule'][:120],'|',x['blocked'])
    for y in x.get('left_out') or []: print('   left out:',json.dumps(y)[:500])
    for d in x.get('decisions') or []:
        if d.get('ruling')=='NOT LEGITIMATE' or d.get('harm'): print('   -',d['id'],'::',d.get('summary','')[:250],'| WHY',d.get('why','')[:700],'| HARM',str(d.get('harm'))[:500],'| more',d.get('asks_more'))
w=sys.argv[1]
if w=='count':
    c=collections.Counter()
    for k,rows in T.items():
        for n,x in enumerate(rows):
            if x.get('by')=='make decide': continue
            c[x.get('by'),'first' if n==0 else 'later','blocked' if x['blocked'] else 'clear']+=1
    for k in sorted(c): print(k,c[k])
for k,rows in sorted(T.items()):
    for x in rows:
        if not x.get('blocked'): continue
        lo=x.get('left_out') or []
        m=any((y.get('asks_more') if isinstance(y,dict) else y) for y in lo) or any(d.get('asks_more') and d.get('ruling')=='NOT LEGITIMATE' for d in x.get('decisions') or [])
        if w=='more' and m and x.get('by')!='rule-check' : pr(k,x)
        if w=='sonnet' and x.get('by')=='rule-check': pr(k,x)
