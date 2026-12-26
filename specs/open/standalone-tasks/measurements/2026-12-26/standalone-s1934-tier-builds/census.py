# the correctness tier's compilers in a `make census` file: how many looks saw one, and the most memory they held together and alone
import json,sys,collections
n=0;pk=[];solo=collections.Counter()
for l in open(sys.argv[1]):
    try:d=json.loads(l);n+=1
    except ValueError: continue
    q=[x for x in d.get('procs',[]) if x['tree']=='check']
    if q:pk.append((round(sum(x['rss_kb'] for x in q)/2**20,2),len(q),d['t'],round(d['anon']/2**30,2)))
    for x in q:solo[x['crate']]=max(solo[x['crate']],round(x['rss_kb']/2**20,2))
pk.sort(reverse=True)
print('looks',n,'with a compiler of the tier',len(pk),'(GiB together, compilers, when, whole container GiB)',pk[:3],'most compilers',max((x[1] for x in pk),default=0))
print(solo.most_common(6))
