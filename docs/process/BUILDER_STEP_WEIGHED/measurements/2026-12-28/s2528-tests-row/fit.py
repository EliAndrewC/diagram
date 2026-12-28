# The least of each crate's runs in trial.txt, and a straight line through them by the crate's size; ms a test. Usage: fit.py trial.txt
import collections,re,statistics as st,sys
v=collections.defaultdict(list); n={}; kb={}
for l in open(sys.argv[1]):
    if m:=re.match(r'(\S+) (\d+) KB (\S+) load \S+ user (\S+) sys (\S+) wall (\S+)',l):
        kb[m[1]]=int(m[2])/1000; v[m[3],m[1]].append(float(m[4])+float(m[5]))
    elif m:=re.match(r'(\S+)   test result: \w+\. (\d+) passed',l): n[m[1]]=max(n.get(m[1],0),int(m[2]))
for s in('from-nothing','body-edit','check-edit','tests-run'):
    y={p:min(a) for (k,p),a in v.items() if k==s}
    b=st.linear_regression([kb[p] for p in y],list(y.values()))
    print(f'{s:13}',{p[4:]:round(a,2) for p,a in y.items()},f'= {b.intercept:.2f} + {b.slope:.2f} a MB, median {st.median(y.values()):.2f}')
ms={p[4:]:round(1000*min(v['tests-run',p])/n[p]) for p in n}; print('ms a test',ms,'median',st.median(ms.values()))
