# per run: wall, place wait (from "record: waiting" notices, one a minute), time's own real/user/sys, units
import json,re,os,datetime as D,sys,glob
p=lambda s:D.datetime.fromisoformat(s.replace('Z','+00:00')).timestamp()
V=json.load(open('/tmp/511-t56-cmds.json'))
q=lambda r,f:r[min(len(r)-1,int(len(r)*f))] if r else None
def st(r): r=sorted(r); return f"n {len(r)}, sum {sum(r)/60:.1f} min, median {q(r,.5):.1f} s, p90 {q(r,.9):.1f} s, max {r[-1]:.1f}" if r else 'none'
for day in ('22','23','24'):
    pre={};post={};bg={}
    for l in open(f'/tmp/511-t56-day{day}.jsonl'):
        d=json.loads(l);i=d.get('id')
        if i not in V: continue
        if d['ev']=='PreToolUse': pre[i]=d
        elif d['ev'].startswith('PostToolUse'): post[i]=d
        elif d['ev']=='BgEnd': bg[i]=d
    for w in ('record-owed','apply-edits'):
        ref=many=one=noend=0;rows=[]
        for i,a in V.items():
            if a['day']!=day or i not in pre: continue
            c=a.get('cmd') or ''
            # heredoc bodies hold prose naming make
            c2=re.sub(r"<<-?\s*'?\"?(\w+)'?\"?.*?\n\1\b",'',c,flags=re.S)
            mk=re.findall(r'\bmake\s+(?:-\S+\s+)*(?:\w+=\S+\s+)*([a-z][\w-]+)',c2)
            if w not in mk: continue
            o=a.get('out','')
            if 'hook error' in o and 'BLOCKED' in o: ref+=1; continue
            if len(mk)>1 or re.search(r'\b(for|while|until)\b.*\bdo\b',c2,re.S): many+=1; continue
            if i in bg: end=p(bg[i]['t']);wall=end-p(pre[i]['t'])
            elif i in post and not post[i].get('bg'): end=p(post[i]['t']);wall=post[i]['ms']/1000
            else: noend+=1; continue
            t0=p(pre[i]['t']);text=o;have='waiting' in o or not re.search(r'>',c2)
            var=dict(re.findall(r'\b([A-Z]\w*)=([^\s;&]+)',c2))
            fs=[re.sub(r'\$\{?(\w+)\}?',lambda m:var.get(m[1],m[0]),f) for f in re.findall(r'>\s*"?([^\s;&|)"]+)',c2)]
            fs+=re.findall(r'written to: (\S+?\.output)',o)
            for f in fs:
                f=f if f.startswith('/') else os.path.join(a.get('cwd') or '/',f)
                try:
                    if f.startswith('/dev') or not t0-1<=os.path.getmtime(f)<=end+60: continue
                    text+=open(f,errors='replace').read();have=True
                except OSError: pass
            n=len(re.findall(r'record: waiting',text))
            tm=re.search(r'real\s+(\d+)m([\d.]+)s\s+user\s+(\d+)m([\d.]+)s\s+sys\s+(\d+)m([\d.]+)s',text)
            tm=[int(tm[k])*60+float(tm[k+1]) for k in (1,3,5)] if tm else None
            u=re.search(r'(\d+) unit\(s\) owed',text)
            rows.append(dict(id=i,wall=wall,n=n,have=have,tm=tm,units=int(u[1]) if u else None,un='UNANSWERED' in c2,q='Q=' in c2,dry='DRY=' in c2,cwd=a.get('cwd'),t=pre[i]['t']))
        one=len(rows)
        print(f'2026-12-{day} {w}: refused by a hook {ref}, in a command with other makes or a loop {many}, no end logged {noend}, timed alone {one}')
        print('   all:',st([r['wall'] for r in rows]))
        h=[r for r in rows if r['have']]
        print('   output kept:',st([r['wall'] for r in h]))
        print('     a place waited for:',st([r['wall'] for r in h if r['n']]),'; wait at least',round(sum((r['n']-1)*60 for r in h if r['n'])/60,1),'min, at most',round(sum(min(r['n']*60,r['wall']) for r in h)/60,1))
        print('     none waited for:',st([r['wall'] for r in h if not r['n']]))
        x=[r for r in h if r['tm']]
        if x: print('     timed by the shell:',len(x),'user+sys median',q(sorted(r['tm'][1]+r['tm'][2] for r in x),.5),'real median',q(sorted(r['tm'][0] for r in x),.5)); 
        us=sorted(r['units'] for r in rows if r['units'] is not None); print('     units owed: n',len(us),'median',q(us,.5),'max',us[-1:] )
        json.dump(rows,open(f'/tmp/511-t56-rows-{day}-{w}.json','w'))
