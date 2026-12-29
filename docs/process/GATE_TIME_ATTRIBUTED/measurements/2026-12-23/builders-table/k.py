exec(open('m.py').read().split("WANT=")[0])
import csv
rows=list(csv.reader(open('compiles.csv')));H=rows[0];rows=rows[1:]
for r in rows:
    d=dict(zip(H,r))
    if ' tool-build ' in d['asked_by']:
        k=(d['task'],d['start_utc'])
        if d['task']=='511 T76' or k==('516 T08','19:36:45'): r[14]='TOOL REBUILD (task edits no crate of it: the base had no kept build)'
        elif k in(('511 T19','19:22:05'),('511 T19','19:38:46')): r[14]='TOOL REBUILD (task edits only a crate l7r-rust builds on; no kept build held the base)'
        else: r[14]='NEEDED (task edits a crate in this program\'s closure)'
    r[14]=r[14].replace('TOO WIDE (over model; cause unread)','OVER WORKSPACE MODEL (outside crates or file times; not read)')
w=csv.writer(open('compiles.csv','w'));w.writerow(H);w.writerows(rows)
def cat(v):
    if v.startswith('TOOL REBUILD'): return 'rebuild'
    if v.startswith('NEEDED (task'): return 'toolneeded'
    if v.startswith(('TOO','OVER')) : return 'wide'
    if v.startswith('NEEDED? '): return 'base'
    if v.startswith('UNEXPL'): return 'unexpl'
    if v.startswith('waited'): return 'sharedwait'
    if v.startswith('FAILED'): return 'failed'
    if v.startswith('NEEDED'): return 'needed'
    return 'noop'
tot=collections.Counter();out=collections.OrderedDict()
S,_=json.load(open('sum.json'))
S=list({(s['task'],s['tree']):s for s in reversed(S)}.values())[::-1]
for s in S:
    I=[i for i in iv if i['task']==s['task'] and i['tree']==s['tree']]
    mine=[dict(zip(H,r)) for r in rows if r[0]==s['task'] and r[1]==s['tree']]
    res=collections.defaultdict(float);comp=lo=hi=0
    for i in I:
        B=blocking(i)
        sp=collections.defaultdict(list)
        for d in mine:
            t0=ts('2026-12-23T'+d['start_utc']+'Z')
            if i['start']-1<=t0<=(i['end'] or NOW):
                sp[cat(d['verdict'])].append([t0,t0+int(d['seconds'])])
                if d['expected_max']!='' and d['crates_compiled']!='' and d['exit']=='0': comp+=int(d['crates_compiled']);lo+=int(d['expected_min']);hi+=int(d['expected_max'])
        for c,v in sp.items():
            res[c]+=ln(union(v))/60; res['B_'+c]+=ln(inter(union(v),B))/60
    for k,v in res.items(): tot[k]+=v
    if s['n'] or s['total']>0.05:
        s2=dict(s);print(s['task'],s['tree'],s['how'],'|n',s['n'],'tot %.1f p50 %.1f max %.1f wait %.1f block %.1f par %.1f'%(s['total'],s['p50'],s['mx'],s['wait'],s['block'],s['total']-s['block']),'| crates %d/%d-%d'%(comp,lo,hi),'|',{k:round(v,1) for k,v in res.items()})
print({k:round(v,1) for k,v in tot.items()})
for k in('total','wait','block','bwait'): print(k,round(sum(s[k] for s in S),1))
# slot-wait blocking by cause

