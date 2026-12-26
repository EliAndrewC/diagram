import json,sys,re,statistics as S
R=[json.loads(l) for l in open(sys.argv[1])]
for t in ('T68','T67'):
    r=[x for x in R if x['tree']==t and x['gate']=='kept']
    d={}; own=[]; lo=[]
    for x in r:
        seen={}
        for c in x['calls']:
            a=re.sub(r'^git (-C \S+ )?','',c['argv']); a=re.sub(r'(-c \S+ ?|--no-optional-locks |--literal-pathspecs )','',a)
            k=' '.join(a.split()[:4])[:34] if a else 'merge/check-attr (cut)'; k=re.sub(r'[0-9a-f]{12,}.*','<sha>',k); k=re.sub(r'refs/\S*','<ref>',k)
            seen[k]=seen.get(k,0)+c['s']
        for k,v in seen.items(): d.setdefault(k,[]).append(v)
        g=sum(c['s'] for c in x['calls']); own.append(x['total']-g)
    print(t,'outside git: median',round(S.median(own),2),'max',round(max(own),2))
    for k,v in sorted(d.items(),key=lambda i:-S.median(i[1]))[:9]: print('  ',k,'n',len(v),'min',round(min(v),2),'median',round(S.median(v),2),'max',round(max(v),2))
    p=sorted(r,key=lambda x:x['total'])
    print('  quickest: total',p[0]['total'],'cpu',p[0]['cpu'],'load',p[0]['load'], ' ratio total/cpu median',round(S.median(x['total']/x['cpu'] for x in r),2))
    print('  slowest five', [(x['total'],x['cpu'],x['psi']['io_some'],x['psi']['cpu_some'],round(x['load'])) for x in p[-5:]])
