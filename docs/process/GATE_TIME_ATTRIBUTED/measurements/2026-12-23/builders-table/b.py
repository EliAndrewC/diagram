exec(open('common.py').read())
import sys
tree,a,b=sys.argv[1],sys.argv[2],sys.argv[3]
for r in sorted(P,key=lambda r:r['t0']):
    if r.get('clone','').endswith('/'+tree) and r['src']=='rust' and a<=r['t0'][11:16]<b and r['step'] not in('format','comments','base','test'):
        d=ts(r['t1'])-ts(r['t0'])
        print(r['t0'][11:19],'%.0f'%d,r['step'],r.get('make'),r.get('code'),r.get('compiled',''),r.get('name',''),[c.replace('rust/gate/crates/','g/').replace('rust/guard/shared/','s/') for c in r.get('crates',[])][:6],len(r.get('crates',[])),str(r.get('wide',''))[:200])
