# usage: python3 -I causes.py <from> <to>
# one line for each check snapshot red at a whole run: what its attempt log and the prefix runs' logs beside it show.
# COMPILE a crate that does not compile; REFS a refs.json refused; else the first failing tests, or the step that said no.
import json,sys,os,re,collections
A,B=sys.argv[1:3]
runs=collections.OrderedDict()
for l in open('/diagram/.git/l7r-lane/lane.jsonl'):
    try:d=json.loads(l)
    except Exception:continue
    if A<=d.get('utc','')<B and d.get('tier')=='check' and d.get('event')=='run' and d.get('code'):
        runs.setdefault(d['id'],[]).append(d)
COMP=re.compile(r'error\[E\d+\].*|error: could not compile.*')
REFS=re.compile(r'(?!rust-checks: SLOW).*(?:refs\.json|process-refs).*')
TEST=re.compile(r"^thread '([^']+)' .*panicked at ([^:]+)")
SAID=re.compile(r'REFUSED.*|.*STALE.*|.*unlisted.*|.*unjudged.*|.*taken-ids:.*|.*reverts-develop:.*|error: .*|warning: unused.*|make: \*\*\*.*')
n=collections.Counter()
for i,rs in runs.items():
    whole=[r for r in rs if not r.get('prefix')]
    if not whole:continue
    c,f,t,s,lost=[],[],[],[],0
    for r in rs:
        w='' if not r.get('prefix') else '(prefix) '
        p=r.get('attempt') or ''
        if not os.path.exists(p):lost+=1;continue
        for x in open(p,errors='replace'):
            x=re.sub(r'\x1b\[[0-9;]*m','',x).rstrip()
            for k,b in((COMP,c),(REFS,f),(SAID,s)):
                m=k.match(x) or (k is COMP and k.search(x))
                if m:
                    v=w+m.group(0).strip()[:150]
                    if v not in b:b.append(v)
            m=TEST.match(x)
            if m and m.group(1) not in t:t.append(m.group(1))
    kind='COMPILE' if c else 'REFS' if f else 'test' if t else 'other'
    n[kind]+=1
    print(i,rs[0]['utc'][5:16],'+'.join(whole[0].get('red') or []),kind,'logs lost %d'%lost if lost else '',(c or f)[:3] or t[:2] or [x for x in s if '67 steps' not in x][:3])
print(dict(n))
