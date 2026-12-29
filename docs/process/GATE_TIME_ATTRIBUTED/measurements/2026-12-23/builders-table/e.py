exec(open('common.py').read())
import sys
tree,a,b,cr=sys.argv[1:5]
for r in sorted(P,key=lambda r:r['t0']):
    if r.get('clone','').endswith('/'+tree) and r['src'] in('rust','hand-in','overlap') and a<=r['t0'][11:16]<b and (cr in str(r.get('crates','')) or r['src']!='rust' and r['step'].startswith(('swap','carry','apply:pick','resume','found'))):
        print(r['t0'][11:19],r['src'],r['step'],r.get('make'),r.get('code'),r.get('compiled',''),len(r.get('crates',[])),str(r.get('wide',''))[:150])
