exec(open('common.py').read())
for i in sorted(iv,key=lambda i:(i['tree'],i['start'])):
    R=[r for r in P if r.get('clone','').endswith('/.worktrees/'+i['tree']) and i['start']<=ts(r['t0'])<=(i['end'] or NOW)]
    C=[r for r in R if r['step'] in('build','check','tool-build','guard-cases')]
    sec=sum(ts(r['t1'])-ts(r['t0']) for r in C)
    fm=lambda x:datetime.datetime.utcfromtimestamp(x).strftime('%H:%M')
    print(i['tree'],i['task'],fm(i['start']),i['end'] and fm(i['end']),i['how'],'nC',len(C),'min %.1f'%(sec/60),'compiled',sum(r.get('compiled',0) for r in C),collections.Counter(r['step'] for r in R))
print(collections.Counter(r.get('make') for r in P if r['src']=='rust'))
