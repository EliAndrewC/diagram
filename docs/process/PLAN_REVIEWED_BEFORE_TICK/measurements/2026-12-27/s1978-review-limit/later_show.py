# S1978: the table of later.py's rows, those handed in under the line's first day apart from those since. usage: later_show.py <later.json> <last hand-in read>
import json,sys
R=[r for r in json.load(open(sys.argv[1])) if r['utc']<=sys.argv[2]]; C='2026-12-26T05:40'   # S1836 landed: from here a small change goes unreviewed
print('| handed in | review | code lines | changes | brought a bug mended within 24 h | taken out as red |\n|---|---|---|---|---|---|')
for per,f in (('before 12-26T05:40Z',lambda r:r['utc']<C),('since',lambda r:r['utc']>=C)):
    for st,nm in (('reviewed','reviewed'),('small','none: small change'),('none','none on record')):
        for a,b in ((1,49),(50,99),(1,99),(100,10**9)):
            v=[r for r in R if f(r) and r['state']==st and a<=r['n']<=b]; k=sum(bool(r['bugs']) for r in v)
            if v: print(f"| {per} | {nm} | {a}-{b if b<10**9 else ''} | {len(v)} | {k} ({100*k/len(v):.1f}%) | {sum(r['red'] for r in v)} |")
