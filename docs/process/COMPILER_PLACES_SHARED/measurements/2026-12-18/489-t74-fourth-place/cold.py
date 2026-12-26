"""Which test builds of the before hours were the first of their crates in their tree (489 T81), read-only: python3 -I cold.py"""
import contextlib,io,os,sys,statistics as st,collections
T=os.path.join(os.path.dirname(os.path.abspath(__file__)),'trial.py')
sys.argv=[T,'2026-12-17T18:00:00Z','2026-12-18T19:00:00Z']
g={'__name__':'t'}
with contextlib.redirect_stdout(io.StringIO()): exec(compile(open(T).read(),T,'exec'),g)
hr=lambda t:g['datetime'].datetime.fromtimestamp(t,g['datetime'].timezone.utc).strftime('%d %H')
first={}
new=collections.defaultdict(list)
by=collections.defaultdict(list)
for h in sorted(g['wide'],key=lambda h:h['a']):
    if h['step']!='build': continue
    k=(h['clone'],str(h.get('crates')))
    cold=k not in first; first.setdefault(k,h['a'])
    by[hr(h['a'])].append((h['b']-h['a'],cold,h['clone'].split('/')[-1],str(h.get('crates'))[:70]))
print('hour builds median firsts(first build of these crates in the tree) median-of-firsts median-of-repeats')
for k,v in sorted(by.items()):
    f=[x[0] for x in v if x[1]]; r=[x[0] for x in v if not x[1]]
    print(k,len(v),round(st.median(x[0] for x in v),1),len(f),round(st.median(f),1) if f else '-',round(st.median(r),1) if r else '-', dict(collections.Counter(x[2] for x in v)))
for k in ('18 15','18 16','18 17'):
    print('==',k)
    for x in by[k]: print('  %.0f first=%s %s %s'%x)
