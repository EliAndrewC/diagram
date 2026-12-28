# the wait from a build's slot to its first compiler place, by the slots' own marks, and the lendings of place 1: a second reading beside
# day.py's Phase lines. usage: marks.py <from> <to>, UTC
import json,os,sys
from datetime import datetime
T=lambda s:datetime.fromisoformat(s.replace('Z','+00:00')).timestamp()
A,B=map(T,sys.argv[1:3])
P=os.path.expanduser('~/.cache/l7r-build-slots/')
H=[]
for f in('holds.1.jsonl','holds.jsonl'):
    for l in open(P+f):
        try:r=json.loads(l);t=T(r['t0'])
        except Exception: continue
        if A<=t<B: H.append((t,r))
H.sort(key=lambda z:z[0])
print('marks',len(H),'from',H and H[0][1]['t0'],'to',H and H[-1][1]['t0'])
for want in('check','other'):
    hold={};g=[]
    for t,r in H:
        if r.get('clone','').endswith('/check')!=(want=='check'): continue
        if r['ev']=='Hold': hold[r['pid']]=t
        elif r['ev']=='Token' and r['pid'] in hold: g.append(t-hold.pop(r['pid']))
    if g: print(want,'builds',len(g),'min waited',round(sum(g)/60,1),'over 1 s',sum(v>1 for v in g),'longest s',round(max(g),1))
print('place 1 lent',sum(r.get('token')=='token-1' and not r['clone'].endswith(('/check','/coordinator')) for t,r in H))
