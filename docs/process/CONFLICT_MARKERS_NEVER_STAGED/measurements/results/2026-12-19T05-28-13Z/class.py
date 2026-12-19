# Of the refusals, those whose command writes a file before its last git add/commit: judged before that write ran.
import sys,json,re
W=re.compile(r"python3|perl\b|sed (-\S+ )*-i|sed -i|\bawk\b.*>|git (-C \S+ )?checkout\b|git (-C \S+ )?restore\b|merge-file|\btee\b|\b(cp|mv)\b|(?<![0-9&])>>?\s*(?!/dev/null|&)\S|make process-refs|make \S+")
G=re.compile(r"\b(add|commit)\b")
b=a=0
for l in open(sys.argv[1]):
    r=json.loads(l)
    if r['event']!='blocked': continue
    c=r.get('command',''); last=[m.start() for m in re.finditer(r"git\b[^;&|\n]*?\b(?:add|commit)\b",c)]
    head=c[:last[-1]] if last else c
    if W.search(head): b+=1
    else:
        a+=1; print(r['utc'],repr(c[:420]),file=sys.stderr)
print(f"blocked\tcommand writes a file before its git add or commit\t{b}\nblocked\tno such write found\t{a}")
