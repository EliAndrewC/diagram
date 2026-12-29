exec(open('common.py').read())
import subprocess,tomllib,os,glob,re,csv
ROOT='/diagram/.worktrees/coordinator/rust'
ws=tomllib.load(open(ROOT+'/Cargo.toml','rb'))
wdeps={k:os.path.normpath(v['path']) for k,v in ws['workspace'].get('dependencies',{}).items() if isinstance(v,dict) and 'path' in v}
man={}
for dp,dn,fn in os.walk(ROOT):
    dn[:]=[d for d in dn if d not in('target','parked')]
    if 'Cargo.toml' in fn:
        m=tomllib.load(open(dp+'/Cargo.toml','rb'))
        if 'package' in m: man[os.path.relpath(dp,ROOT)]=m
def pdeps(c,dev):
    m=man[c];out=set()
    secs=['dependencies','build-dependencies']+(['dev-dependencies'] if dev else [])
    for s in secs:
        for k,v in m.get(s,{}).items():
            if isinstance(v,dict) and 'path' in v: p=os.path.normpath(os.path.join(c,v['path']))
            elif isinstance(v,dict) and v.get('workspace') and k in wdeps: p=wdeps[k]
            else: continue
            if p in man and p!=c: out.add(p)
    return out
D={c:pdeps(c,False) for c in man}
def down(c,acc):
    for d in D[c]:
        if d not in acc: acc.add(d);down(d,acc)
    return acc
TC={c:down(c,{c}) for c in man}
def closure(S):
    a=set()
    for c in S:
        a|=TC[c]
        for d in pdeps(c,True): a|=TC[d]
    return a
crs=sorted(man,key=len,reverse=True)
def crate_of(p):
    for c in crs:
        if p.startswith(c+'/'): return c
def src(p): # crate of a file a build reads; a test file is marked T:<crate> (only its own test target)
    if p.endswith(('.md','.profraw')): return None
    c=crate_of(p)
    if c and ('/tests/' in p or p.endswith(('/tests.rs','_tests.rs'))): return 'T:'+c
    return c
PROJ='/home/agent/.claude/projects/-diagram--worktrees-'
def transcripts(i):
    out=[]
    for f in glob.glob(PROJ+i['tree']+'/*.jsonl'):
        first=None
        for l in open(f,errors='replace'):
            m=re.search(r'"timestamp":"([^"]+)"',l)
            if m: first=ts(m.group(1));break
        if first and i['start']-30<=first<=(i['end'] or NOW): out.append(f)
    return out
def records(f):
    fs=[f]+glob.glob(f[:-6]+'/subagents/*.jsonl')
    for n,x in enumerate(fs):
        for l in open(x,errors='replace'):
            try:r=json.loads(l)
            except:continue
            if 'timestamp' in r: yield n,r
def edits(i):
    E=[];tag='/.worktrees/'+i['tree']+'/rust/'
    for f in transcripts(i):
        for n,r in records(f):
            c=r.get('message',{}).get('content')
            if isinstance(c,list):
                for b in c:
                    if isinstance(b,dict) and b.get('type')=='tool_use' and b['name']=='Bash':
                        cmd=b['input'].get('command','')
                        if re.search(r'sed +(-[a-zA-Z]+ +)*-i|perl +-[0-9a-zA-Z]*i|\.write\(|write_text|open\([^)]*,\s*.w|cat +>|tee |git (checkout|merge|apply|mv|rm|restore)|make +(lint-fix|format)',cmd):
                            for m_ in re.findall(r'rust/([\w/]+\.(?:rs|toml|jinja))',cmd):
                                cr=src(m_)
                                if cr: E.append((ts(r['timestamp']),cr))
                    if isinstance(b,dict) and b.get('type')=='tool_use' and b['name'] in('Edit','Write'):
                        p=b['input'].get('file_path','')
                        if tag in p:
                            q=p.split(tag)[1]; cr=src(q)
                            if cr: E.append((ts(r['timestamp']),cr))
    for f in glob.glob('/diagram/.git/l7r-events/*.jsonl'):
        for l in open(f,errors='replace'):
            if '"writes"' not in l or tag not in l or '2026-12-23T' not in l: continue
            r=json.loads(l)
            if 't' not in r: continue
            t=ts(r['t'])
            if not i['start']<=t<=(i['end'] or NOW): continue
            for p in r.get('writes',[]):
                if tag in p:
                    cr=src(p.split(tag)[1])
                    if cr: E.append((t-r.get('ms',0)/1000,cr))
    # HEAD moves (reflog): every file differing between consecutive heads was rewritten
    for l in open('/diagram/.git/worktrees/%s/logs/HEAD'%i['tree']):
        h=l.split('\t')[0].split()
        old,new,t=h[0],h[1],int(h[-2])
        if not i['start']<=t<=(i['end'] or NOW) or old==new or old.strip('0')=='': continue
        o=subprocess.run(['git','-C','/diagram/.worktrees/coordinator','diff','--name-only',old,new,'--','rust'],capture_output=True,text=True).stdout.split()
        for p in o:
            cr=src(p[5:])
            if p in('rust/Cargo.lock','rust/Cargo.toml'): E.append((t,'LOCK'))
            elif cr: E.append((t,cr))
    return sorted(E)
def union(iv_):
    out=[]
    for a,b in sorted(iv_):
        if out and a<=out[-1][1]: out[-1][1]=max(out[-1][1],b)
        else: out.append([a,b])
    return out
def ln(u): return sum(b-a for a,b in u)
def inter(u,v):
    out=[]
    for a,b in u:
        for c,d in v:
            x,y=max(a,c),min(b,d)
            if y>x: out.append([x,y])
    return union(out)
def blocking(i):
    # blocking = a foreground make/wait call, or an idle gap after an end of turn
    B=[]
    for f in transcripts(i):
        use={};last=None
        for n,r in records(f):
            if n: continue
            t=ts(r['timestamp']);c=r.get('message',{}).get('content')
            if r.get('type')=='assistant' and isinstance(c,list):
                for b in c:
                    if b.get('type')=='tool_use': use[b['id']]=(t,b)
                last=('text' if not any(b.get('type')=='tool_use' for b in c) else 'tool',t)
            elif r.get('type')=='user':
                res=[b for b in c if isinstance(b,dict) and b.get('type')=='tool_result'] if isinstance(c,list) else []
                for b in res:
                    u=use.get(b.get('tool_use_id'))
                    if u:
                        t0,tu=u;inp=tu['input'];cmd=inp.get('command','')
                        if tu['name'] in('Agent','Task') or (tu['name']=='Bash' and not inp.get('run_in_background') and (t-t0>30 or re.search(r'\bmake\b|wait|sleep|until |while ',cmd))) or tu['name'] in('Monitor','TaskOutput'): B.append((t0,t))
                if not res and last and last[0]=='text' and t-last[1]<3600: B.append((last[1],t))
                last=('user',t)
    return union(B)
WANT=['516 T08','511 T23','516 T01','511 T21','511 T19','509 T48','main r698','511 T76','516 T54','501 T18','511 T93','511 T27','511 T12','502 T29','516 T19','516 T03','511 T22','511 T13','519 T07','511 T63','502 T20']
rows=[];summ=[]
for i in sorted(iv,key=lambda i:i['start']):
    if i['tree'].startswith('light') or i['task'] not in WANT: continue
    R=sorted([r for r in P if r.get('clone','').endswith('/.worktrees/'+i['tree']) and i['start']<=ts(r['t0'])<=(i['end'] or NOW) and r['src']=='rust'],key=lambda r:r['t0'])
    waits=[(ts(r['t0']),ts(r['t1'])) for r in R if r['step'] in('slot-wait','tool-wait')]
    E=edits(i);built={};tells={}
    moves=[ts(r['t0']) for r in P if r.get('clone','').endswith('/'+i['tree']) and r['src'] in('hand-in','overlap') and i['start']<=ts(r['t0'])<=(i['end'] or NOW) and r['step'].startswith(('swap','carry','apply','resume'))]
    spans=[]
    tn=0
    for r in R:
        s=r['step']
        if s=='slot-tell': tells[tuple(r.get('crates',[]))]=r.get('wide',[]); continue
        if s not in('build','check','tool-build','tool-wait','guard-cases'): continue
        t0,t1=ts(r['t0']),ts(r['t1']);spans.append((t0,t1))
        w=ln(inter([[t0,t1]],union(waits)));
        if s=='tool-wait': w=t1-t0
        comp=r.get('compiled');crates=[c[5:] if c.startswith('rust/') else c for c in r.get('crates',[])]
        lo=hi=None;moved='';verdict=''
        if s in('build','check'):
            cl=closure([c for c in crates if c in man])
            own={c for c in crates} if s=='build' else {c for c in crates}
            def last_edit(u): return max([t for t,c in E if (c in TC[u] or (u in own and c=='T:'+u)) and t<t0],default=None)
            lo=unk=0;mv=set()
            for u in cl:
                le=last_edit(u);lb=built.get((s,u))
                if lb is None:
                    if le: lo+=1
                    else: unk+=1
                elif le and le>lb: lo+=1
            if s in('build','check'):
                for c in crates:
                    lt=built.get(('test'+s,c)); le=last_edit(c)
                    if lt is None:
                        if built.get((s,c)) is not None and not (le and le>built[(s,c)]): unk+=1
            hi=lo+unk
            since=max([built.get((s,u),i['start']) for u in cl],default=i['start'])
            mv={c for t,c in E if (c in cl or c=='LOCK' or c[2:] in crates) and t<t0 and t>min([built.get((s,u),i['start']) for u in cl],default=0)}
            moved=' '.join(sorted(mv))
            base=any(min([built.get((s,u),i['start']) for u in cl],default=0)<m<t0 for m in moves)
            if comp is None: verdict='FAILED BUILD (count not recorded)' if r.get('code') else 'count not recorded'
            elif comp==0: verdict='no-op (nothing compiled)'
            elif comp<=lo: verdict='NEEDED'
            elif comp<=hi: verdict='NEEDED? (first build of %d units here: base)'%min(comp-lo,hi-lo)
            elif any(c=='LOCK' and min([built.get((s,u),i['start']) for u in cl],default=0)<t<t0 for t,c in E): verdict='TOO WIDE (lockfile or workspace manifest moved by a new base)'
            elif hi==0: verdict='UNEXPLAINED (no edit of it found)'
            else: verdict='TOO WIDE (over model; cause unread)'
            if r.get('code')==0:
                for u in cl: built[(s,u)]=t0
                for c in crates: built[('test'+s,c)]=t0
        elif s=='tool-build': verdict='TOOL (see report)'
        elif s=='tool-wait': verdict='waited on a shared build'
        else: verdict='NEEDED? guard cases'
        rows.append([i['task'],i['tree'],datetime.datetime.fromtimestamp(t0,datetime.timezone.utc).strftime('%H:%M:%S'),(r.get('make') or 'hook/launcher')+' '+s+(' '+r['name'] if r.get('name') else ''),';'.join(crates)[:200],round(t1-t0),round(w),round(t1-t0-w),'' if comp is None else comp,moved,'' if lo is None else lo,'' if hi is None else hi,'' if comp is None or hi is None else comp-hi,r.get('code'),verdict,r.get('wide') if isinstance(r.get('wide'),str) else ' | '.join(tells.get(tuple(r.get('crates',[])),[])) ])
    U=union(spans);W=union(waits);B=blocking(i)
    durs=sorted((ts(r['t1'])-ts(r['t0']))/60 for r in R if r['step']=='tool-build' or (r['step'] in('build','check') and r.get('compiled')!=0))
    summ.append(dict(task=i['task'],tree=i['tree'],how=i['how'],n=len(durs),noop=sum(1 for r in R if r['step'] in('build','check') and r.get('compiled')==0),total=ln(U)/60,p50=durs[len(durs)//2] if durs else 0,mx=durs[-1] if durs else 0,wait=ln(inter(U,W))/60,block=ln(inter(U,B))/60,bwait=ln(inter(inter(U,B),W))/60,tr=len(transcripts(i)),cr=sum(r.get('compiled',0) for r in R),after19=ln(inter(U,[[ts('2026-12-23T19:00:00Z'),NOW]]))/60))
with open('compiles.csv','w') as f:
    w=csv.writer(f);w.writerow('task tree start_utc asked_by crates_asked seconds wait_s compile_s crates_compiled changed_crates_recorded expected_min expected_max excess_over_max exit verdict wide_reason'.split());w.writerows(rows)
json.dump([summ,rows],open('sum.json','w'))
for s in summ: print(s['task'],s['tree'],s['how'],'n',s['n'],'noop',s['noop'],'tot %.1f p50 %.1f max %.1f wait %.1f block %.1f bwait %.1f'%(s['total'],s['p50'],s['mx'],s['wait'],s['block'],s['bwait']),'cr',s['cr'],'tr',s['tr'],'after19 %.1f'%s['after19'])
C=collections.defaultdict(lambda:[0,0,0])
for r in rows:
    k=(r[14].split('(')[0] if not r[14].startswith('NEEDED?') else 'NEEDED? base');C[k][0]+=1;C[k][1]+=r[5]/60;C[k][2]+=r[6]/60
print(dict(C))
for r in rows:
    if r[14].startswith(('TOO','REPEAT')): print(r[0],r[2],r[3],r[4][:60],r[8],r[10],r[11],r[5],r[14][:20],r[15][:120])
