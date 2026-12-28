# The guard's eight suites in the pool trees, wall seconds a run (one-crate steps; whole suite apart from chosen tests), and the guard crates' compile seconds
# a unit by why they were compiled. usage: suites.py <window.json>...
import json,re,sys,collections,statistics as st
pool=lambda d:re.search(r'/b\d+$',d.get('clone') or '')
G=('guard','command_rules','run_state','upkeep','session','builders','questions','tree_rules')
for f in sys.argv[1:]:
    rows=json.load(open(f)); print('==',f)
    R=collections.defaultdict(list);multi=[0,0]
    for d in rows:
        if d.get('step')!='test' or not pool(d): continue
        c=d.get('crates') or []
        g=[x for x in c if 'rust/guard' in x and 'shared' not in x]
        if not g: continue
        if len(c)>1: multi[0]+=1; multi[1]+=d['s']; continue
        R[(g[0].split('/')[-1],'chosen' if d.get('only') else 'whole')].append((round(d['s'],1),d.get('task'),d['t0'][5:16],d.get('code')))
    print('steps of several crates',multi)
    for w in('whole','chosen'):
        A=[x[0] for k,v in R.items() if k[1]==w for x in v]
        if A: print(w,len(A),'runs, sum',round(sum(A)),'s, median',st.median(A),'mean',round(st.mean(A),1),'without the largest',round((sum(A)-max(A))/max(1,len(A)-1),1))
        for g in G:
            v=[x[0] for x in R[(g,w)]]
            if v: print('  ',g,len(v),'median',st.median(v),'mean',round(st.mean(v),1),'max',max(v))
    print('longest',sorted((x+k for k,v in R.items() for x in v),reverse=True)[:6])
    U=collections.defaultdict(list)
    for d in rows:
        if d.get('step')!='build' or not pool(d): continue
        for x in d.get('units') or []:
            if x['crate'].startswith('l7r_guard'):
                w=x.get('why') or 'none'
                U[('test' if x['kind'].startswith('test') else 'lib','nothing' if w.startswith('none') else 'other',x.get('profile'))].append(x.get('secs',0))
    print('guard unit min',round(sum(map(sum,U.values()))/60,1))
    for k,v in sorted(U.items(),key=str): print('  ',k,len(v),'mean s',round(st.mean(v),1),'median',round(st.median(v),1),'under 1 s',sum(x<1 for x in v))
