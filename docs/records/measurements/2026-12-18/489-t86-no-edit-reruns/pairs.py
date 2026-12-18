import io,contextlib,json
B='/home/agent/.claude/jobs/dee7e504/tmp/bc/'
src=open(B+'a5.py').read().split("print('total cycles'")[0].replace("open('a4.pkl'","open('"+B+"a4.pkl'")
g={}
with contextlib.redirect_stdout(io.StringIO()): exec(src,g)
F=g['F']; S={s['sid']:s for s in g['S']}
c0=[x for x in g['pairs'] if x['k']=='c0']
print(len(c0),round(sum(x['c']['wall'] for x in c0)))
for n,x in enumerate(c0,1):
    s=S[x['s']];p,c=x['p'],x['c']
    print(f"\n##### {n} {x['s'][:12]} {s['first'][14:24]} {F(p['t'])} -> {F(c['t'])} {p['kind']}->{c['kind']} first {p['wall']:.0f}s second {c['wall']:.0f}s exit {p['exit']} bg {p['bg']}")
    print('CMD1:',p['cmd'][-420:]); print('OUT1:',p['res'][-450:])
    words=[]
    for l in open(s['f']):
        try:d=json.loads(l)
        except ValueError: continue
        if d.get('type')!='assistant' or not d.get('timestamp'): continue
        t=g['T'](d['timestamp'])
        if not p['t']<t<=c['t']+1: continue
        for y in d['message'].get('content',[]):
            if y.get('type')=='text': words.append('SAY '+y['text'][:350])
            elif y.get('type')=='tool_use' and t<c['t']: words.append('RUN '+str(y['input'].get('command',y['input']))[:200])
    print('BETWEEN:','\n   '.join(words[-7:]))
    print('CMD2:',c['cmd'][-420:]); print('OUT2:',c['res'][-250:])
