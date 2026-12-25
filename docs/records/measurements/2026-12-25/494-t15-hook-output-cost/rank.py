# Rank hook messages by what they cost the sessions. Usage: rank.py [from] [until] [n]; reads /tmp/494-t15-ev?.jsonl
import json,glob,re,collections,sys,statistics as S,datetime
A=sys.argv[1] if len(sys.argv)>1 else '2026-12-15'; B=sys.argv[2] if len(sys.argv)>2 else '2026-12-25'
N=int(sys.argv[3]) if len(sys.argv)>3 else 40
CPT=2.18
days=(datetime.date.fromisoformat(B)-datetime.date.fromisoformat(A)).days
def clean(t):
    t=re.sub(r'^(Pre|Post)ToolUse:\S+ hook \w+: ?(\[[^\n]*?\]: ?)?','',t); t=re.sub(r'^(Subagent)?Stop hook feedback:\s*(\[[^\n]*?\]: ?)?','',t)
    return re.sub(r'\x1b\[\d*m','',t).strip()
HAND=[('newline inside a -m','shell-check'),('separate -m messages','shell-check'),('can hide its','shell-check'),('FILINGS NOT FILED','unfiled'),('READY FOR THE GM','escalation'),('PROMISED FOR LATER','promise'),('OFFER UNFILTERED','escalation'),('a block of this reply','review-round'),('the coordinating session writes only','coordinator'),('Issue watch','(laptop issue-watch)'),('GUARD FILE written from a shell','make-only'),('is a GUARD, not ordinary','guard-file'),('This is a GUARD file','guard-file'),('root Makefile, a GUARD','guard-file'),("builder's context is",'context-cap'),('Memory watch','(laptop memwatch)'),('Missing: ','(laptop)'),('path inside the mirror','main-tree'),('the MIRROR','main-tree'),('process-match pattern','no-poll'),('BATCHING NOTICE','batching'),('WAKE NOTICE','wake-calls'),('scoped to this working tree','no-poll'),("over the lane's logs",'coordinator'),('make run','no-poll'),('POLL_OK permitted','no-poll'),('BACKGROUNDED for you','no-poll'),('would throw away','discard'),('conflict marker','conflict-marker'),('still carries a m','conflict-marker'),('still c','conflict-marker'),('MAKE RUN THIS SESSION','finished-run'),("plan review. Nothing",'review-round'),('dispatch(es) a guard refused','pair'),('Rust binary run directly','make-only'),('run outside make','make-only'),('STANDING PROMISE','promise'),('QUESTION','escalation'),('heredoc body','shell-check'),('does not parse','shell-check'),('OWED, DUE','owed'),('archive','archive-first')]
def guard(t):
    m=re.match(r'BLOCKED \(([a-z-]+)',t) or re.match(r'([a-z][a-z-]+): ',t)
    if m: return {'attempts':'blocked-fetch','ledger-owed':'ledger'}.get(m[1],m[1])
    for w,g in HAND:
        if w in t[:160]: return g
    return '?'
def key(t):
    h=re.sub(r"/\S+|\S+/\S+",'<p>',t.replace('\n',' '));h=re.sub(r'`[^`]*`','`..`',h);h=re.sub(r"\d[\d,.]*",'N',h);h=re.sub(r"\b(main|N) [rT]N(,N?:?TN)*",'<task>',h)
    return h[:52]
R=collections.defaultdict(list);seen=set();stopt=[]
for f in sorted(glob.glob('/tmp/494-t15-ev?.jsonl')):
    for l in open(f):
        e=json.loads(l)
        if e['uuid'] in seen: continue
        seen.add(e['uuid'])
        if not A<=e['ts'][:10]<B: continue
        t=clean(e['text']); parts=re.split(r'\n\n(?=(?:\x1b\[\d*m)?BLOCKED)',t) if e['k']=='refusal' else [t]
        for i,p in enumerate(parts):
            if not p.strip(): continue
            g=guard(p); forced=raw=wt=0; change=None
            if i==0 and e['nctx'] is not None:
                if e['k']=='refusal':
                    alone=e['tcalls']<=1
                    if alone: forced=1; raw=e['nctx']+(e['nout'] or 0); wt=(e['nread'] or 0)*.1+(e['nctx']-(e['nread'] or 0))*1.25+5*(e['nout'] or 0)
                    nc=e.get('ncalls') or []; old=e.get('sig') or ''
                    nk=[c for c in nc]
                    if not nk: change='no call'
                    elif any(re.search(r'\b[A-Z_]+_OK\b',c) and not re.search(r'\b[A-Z_]+_OK\b',old) for c in nk): change='escape'
                    elif old and any(c[:3000]==old for c in nk): change='same again'
                    else: change='changed'
                elif e['k']=='stop':
                    forced=1; raw=e['nctx']+(e['nout'] or 0); wt=(e['nread'] or 0)*.1+(e['nctx']-(e['nread'] or 0))*1.25+5*(e['nout'] or 0)
                    change='changed' if e.get('aftercalls') else 'no call'
            tok=len(p)/CPT; carry=tok*e.get('later',0)
            R[(g,e['k'],key(p))].append(dict(tok=tok,ch=len(p),carry=carry,forced=forced,raw=raw,wt=wt,change=change,sub=e['sub'],d=e['ts'][:10],fol=max(0,e.get('nturns',1)-1),text=p))
def row(v):
    n=len(v);tok=sum(x['tok'] for x in v);car=sum(x['carry'] for x in v);raw=sum(x['raw'] for x in v)
    c=collections.Counter(x['change'] for x in v if x['change'])
    we=tok*1.25+car*.1+sum(x['wt'] for x in v)
    return dict(n=n/days,med=S.median(x['tok'] for x in v),tok=tok/days,carry=car/days,forced=sum(x['forced'] for x in v)/days,fr=raw/days,total=(tok+raw)/days,we=we/days,c=dict(c),last=max(x['d'] for x in v)[5:],r3=sum(x['d']>='2026-12-22' for x in v)/3)
def show(rows,w):
    for k,r in rows: print(f"{w(k)} | {r['n']:.1f} | {r['med']:.0f} | {r['tok']/1e3:.1f} | {r['carry']/1e3:.0f} | {r['forced']:.1f} | {r['fr']/1e3:.0f} | {r['total']/1e3:.0f} | {r['we']/1e3:.0f} | {r['r3']:.0f} | {r['last']} | {r['c']}")
if __name__=='__main__':
    print('window',A,B,days,'days; firings/day | median tok | msg ktok/day | carried ktok/day | forced turns/day | forced ktok/day | total ktok/day | weighted ktok/day | after')
    M=sorted(((k,row(v)) for k,v in R.items()),key=lambda x:-x[1]['total'])
    al=[x for v in R.values() for x in v]; print('ALL',{k:(round(v,1) if isinstance(v,float) else v) for k,v in row(al).items()})
    show(M[:N],lambda k:f"{k[0]} | {k[1]} | {k[2]}")
    G=collections.defaultdict(list)
    for k,v in R.items(): G[k[0]]+=v
    print('--- by guard'); show(sorted(((k,row(v)) for k,v in G.items()),key=lambda x:-x[1]['total'])[:N],str)
