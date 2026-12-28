# S1978: what was found later of each change handed in, reviewed or not. A change is counted found wrong where `make bug-origins` names it
# (its task and a commit handed in under it) as what brought a bug mended within 24 h of its hand-in, or the lane took it out as red.
# usage: later.py <hand-ins of 12-18..12-26> <hand-ins since> <out json>
import json,sys,glob,re,subprocess,collections
from datetime import datetime as D,timedelta
G='/diagram/.git/'
H=[h for h in json.load(open(sys.argv[1])) if h['utc']>='2026-12-25T00:00']+json.load(open(sys.argv[2]))
seen=set(); H=[h for h in H if not (h['commit'] in seen or seen.add(h['commit']))]
sh=lambda *a: subprocess.run(['git','-C','/diagram',*a],capture_output=True,text=True,errors='replace').stdout
key=lambda t: t.replace('standalone ','').strip()
f=lambda s:D.fromisoformat(s.replace('Z','+00:00'))
# reviewed: a verdict of the task on record
rev={}
for p in glob.glob(G+'l7r-plan-reviews/*.json')+[ x for x in sh('ls-files','--',':(glob)specs/**/archive/plan-review/*.json').split()]:
    try: r=json.load(open(p))
    except Exception: continue
    n=re.split(r'[-/]',p.split('/')[-1])[0]
    if '/archive/' in p:
        m=re.search(r'features/(\d+)',p); n=m[1] if m else 'standalone'
    for t,v in (r.get('tasks') or {}).items():
        if isinstance(v,dict) and v.get('verdict'): rev[t if t.startswith('S') else f'{n} {t}']=v['verdict']
small=set()
for tip in ('develop','staging'):
    for pl in sh('grep','-l','-F','**Small change.**',tip,'--','specs').split('\n'):
        if not pl: continue
        t=sh('show',pl); path=pl.split(':',1)[1]
        m=re.search(r'features/(\d+)',path); fe=m[1] if m else ''
        parts=re.split(r'^### ',t,flags=re.M)
        name=path.split('/')[-1][:-3]
        for s in parts:
            if re.search(r'^\*\*Small change\.\*\*(?! <)',s,re.M):
                i=re.match(r'((?:S|T)\d+)',s) or re.search(r'((?:S|T)\d+)$',name)
                if i: small.add(i[1] if i[1][0]=='S' else f'{fe} {i[1]}')
bugs=collections.defaultdict(list); fixes=0
for p in glob.glob(G+'l7r-bug-origins/*/*.json'):
    b=json.load(open(p)); fixes+=1
    t=min((sh('show','-s','--format=%cI',c).strip() for c in b['commits']),default='')
    for o in b['brought_by']: bugs[key(o['task'] or '')].append((o['commit'],t,b['task'],b['sure'],b['title'][:150],p)); bugs[o['commit']].append((o['commit'],t,b['task'],b['sure'],b['title'][:150],p))
out=collections.defaultdict(list)
for l in open(G+'l7r-lane/lane.jsonl'):
    try: e=json.loads(l)
    except ValueError: continue
    if e.get('event')=='eject' and e.get('why')=='red': out[e['change']].append(e['utc'])
R=[]
for h in H:
    if not h['code'] or h['n']<1: continue
    ts=[key(x) for x in re.split(r',(?=\S)',h['task'])]
    ts=[ts[0]]+[(ts[0].split()[0]+' '+x) if ' ' in ts[0] and ' ' not in x else x for x in ts[1:]]
    st='reviewed' if any(t in rev for t in ts) else 'small' if any(t in small for t in ts) else 'none'
    t0=f(h['utc']); hit=[]
    for t in ts+[h['commit']]:
        for c,when,fix,sure,title,p in bugs.get(t,[]):
            if when and when>'' and fix not in [key(x) for x in ts]:
                a=(f(when)-t0).total_seconds()/3600
                if 0<a<=24: hit.append([fix,sure,round(a,1),title])
    hit=[list(x) for x in {tuple(x) for x in hit}]
    R.append(dict(utc=h['utc'],task=','.join(ts),commit=h['commit'],n=h['n'],state=st,bugs=hit,red=bool(out.get(h['commit']))))
json.dump(R,open(sys.argv[3],'w'),indent=0)
