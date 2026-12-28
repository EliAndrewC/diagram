from cls import *
allr=[r for r in rows if r[0]>=15]
small=[r for r in allr if 0<size.get(r[1],0)<=10]
def scan(rs,show=False):
    err=collections.Counter();ex={};pers=0;reread=0;opening=0;alone=0;t=collections.Counter()
    for r in rs:
        for k,(i,_) in enumerate(r[4]):
            es=[]
            for n,inp,id in r[3][i]:
                e,res=r[5].get(id,(0,''))
                if e:
                    key=n+' '+re.sub(r'[\d/][\w./-]*','#',res[:110]).replace('\n',' '); err[key]+=1; ex.setdefault(key,(r[1],k,str(inp)[:150],res[:700])); es.append(1)
                if 'persisted-output' in res[:40]: t['cut outputs']+=1; t['cut outputs in turns 0-2']+= k<3
                c=str(inp)
                if 'tool-results/' in c: t['calls re-reading a kept output']+=1
                if k>0 and k<4 and 'docs/instructions/builder/' in c or 'tool-results/' in c and k<4: es.append(2)
            if es and all(x==1 for x in es) and len(es)==len(r[3][i]): t['turns wholly refused']+=1
            if 1 in es: t['turns with a refusal']+=1
            if 2 in es: t['turns re-reading the opening']+=1
    return err,ex,t
for nm,rs in(('small',small),('all',allr)):
    err,ex,t=scan(rs);print(nm,len(rs),{k:round(v/len(rs),2) for k,v in t.items()})
    for k,v in err.most_common(16):print(f'  {v/len(rs):.2f}',k[:140])
for k,v in err.most_common(6):print('==',ex[k])
print()
for nm,rs in(('small',small),('all',allr)):
    c=0;w=0;ov=[];nx=0;okused=0;wholly=0;files=collections.Counter()
    for r in rs:
        for k,(i,_) in enumerate(r[4]):
            hit=False
            for n,inp,id in r[3][i]:
                e,res=r[5].get(id,(0,''))
                if 'WHOLE_READ_OK=' in str(inp) and not e: okused+=1
                m=re.search(r'this one reads (\d+)',res) if e and re.search(r'reads at most \d+ bytes',res) else None
                if m: c+=1;ov.append(int(m[1]));hit=True;files['tool-results' if 'tool-results' in res else 'rs' if '.rs:' in res else 'docs/' if '/docs/' in res else 'other']+=1
            w+=hit
    ov.sort();print(nm,'cap refusals/task',round(c/len(rs),2),'turns with one',round(w/len(rs),2),'escapes used/task',round(okused/len(rs),2),'bytes asked quartiles',ov[len(ov)//10],ov[len(ov)//4],ov[len(ov)//2],ov[3*len(ov)//4],ov[9*len(ov)//10],files)
