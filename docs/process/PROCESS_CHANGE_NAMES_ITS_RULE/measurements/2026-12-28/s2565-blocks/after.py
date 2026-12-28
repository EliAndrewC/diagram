# usage: reviews.py <SINCE> <UNTIL> r.jsonl beside this file, then after.py R|T <from> <to> <ids, by comma> <characters>  (R: the 20 of the 54, T: the 12 of the 31)
# for each blocked task passed over: the block's words and what its builder edited between that verdict and the next review of the task (or 40 minutes)
import sys,json,re,os,random,datetime
W=os.path.dirname(os.path.abspath(__file__)); sys.path.insert(0,W)
import pick
R=[json.loads(l) for l in open(W+'/r.jsonl')]
def runs(of,i): return sorted([r for r in R if re.search(r'\b'+i+r'\b',r['first'])],key=lambda r:r['t0'])
def words(f):
    last=''
    for l in open(f,errors='replace'):
        if '"type":"text"' not in l and '"text"' not in l: continue
        d=json.loads(l)
        if d.get('type')=='assistant':
            for x in (d.get('message') or {}).get('content') or []:
                if x.get('type')=='text': last=x['text']
    return last
def edits(par,a,b):
    out=[]
    for l in open(par,errors='replace'):
        if '"tool_use"' not in l: continue
        d=json.loads(l); t=d.get('timestamp','')[:19]
        if not a<t<b: continue
        for x in (d.get('message') or {}).get('content') or []:
            if x.get('type')!='tool_use': continue
            p=x['input']
            if x['name'] in('Edit','Write'):
                out.append((t[11:],re.sub(r'^/diagram/(.worktrees/[^/]+/)?','',p.get('file_path','')),(p.get('new_string') or p.get('content') or '')))
            elif x['name']=='Bash' and re.search(r"sed -i|<<|git rm|git mv",p.get('command','')): out.append((t[11:],'SH',p['command']))
    return out
def case(of,i,rows):
    rs=runs(of,i); res=[]
    for k,r in enumerate(rs):
        r['last']=words(r['f'])
        if not re.search(r'BLOCKED|NOT LEGITIMATE',r['last'][:700]): continue
        par=re.sub(r'/subagents/.*','.jsonl',r['f'])
        nxt=rs[k+1]['t0'] if k+1<len(rs) else (datetime.datetime.fromisoformat(r['t1'])+datetime.timedelta(minutes=40)).isoformat()
        res.append((r,edits(par,r['t1'],nxt) if os.path.exists(par) else None))
    return res
random.seed(2565)
RS=random.sample(pick.A,20); AS=random.sample(pick.B,12)
def show(L,n=1900):
    for of,i,rows in L:
        print('\n########',of,i,[x.get('blocked') for x in rows])
        for r,e in case(of,i,rows):
            print('>>',r['t1'],r['last'][:n])
            print('-- edits:',[(t,f,c[:260] if f!='SH' else c[:420]) for t,f,c in e or []][:14] if e is not None else 'NO PARENT')
if __name__=='__main__':
    print([i for _,i,_ in RS],[i for _,i,_ in AS])
    w,a,b,o=sys.argv[1:5]; o=o.split(','); show([x for x in (RS if w=='R' else AS)[int(a):int(b)] if x[1] in o],int(sys.argv[5]))
