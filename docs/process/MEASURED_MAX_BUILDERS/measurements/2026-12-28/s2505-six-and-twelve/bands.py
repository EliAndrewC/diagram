# S2505 by bands of builders, at the 25 W cap alone, battery, trims and the kill left out
import json,statistics as st,collections as C,calendar,time
R=[json.loads(l) for l in open('/home/agent/.claude/jobs/dee7e504/tmp/arms/probe.jsonl')]
T=lambda u:calendar.timegm(time.strptime(u,'%Y-%m-%dT%H:%M:%SZ')); hm=lambda u:u[11:16]
out=lambda u:any(a<=hm(u)<b for a,b in(('17:00','17:06'),('20:00','20:10'),('19:29','19:59'),('20:30','20:36')))
band=lambda h:None if h is None else '10-13' if h>=10 else '5-7' if 5<=h<=7 else '3-4' if h in(3,4) else None
caps=[(T(r['utc']),r['cap_w']) for r in R if r.get('cap_w')]
flat=lambda a,b:{round(k) for t,k in caps if a<=t<=b}=={25}
B=C.defaultdict(lambda:C.defaultdict(list)); p=None; h=None
for r in R:
    if r['kind']=='count':
        if p and band(p.get('held')) and band(p['held'])==band(r.get('held')) and 'own_psi' in p and not out(r['utc']) and not out(p['utc']) and flat(T(p['utc']),T(r['utc'])):
            t=(sum(r['stat'])-sum(p['stat']))/2200; b=B[band(p['held'])]; d=t*2200
            if t>20:
                b['min'].append(t/60); b['held'].append(p['held']); b['idle%'].append(100*(r['stat'][3]-p['stat'][3])/d); b['cores used'].append((r['usage']-p['usage'])/1e6/t)
                for k,s,n in(('cpu','some','wait cpu%'),('io','some','wait disk%'),('memory','some','wait ram%')): b[n].append((r['own_psi'][k][s]-p['own_psi'][k][s])/t/1e4)
                b['reread MB/s'].append((r['refault']-p['refault'])*4096/1e6/t)
                x,y=r['disks']['image'],p['disks']['image']; b['read MB/s'].append((x['read_sectors']-y['read_sectors'])*512/1e6/t)
        p=r; h=r.get('held')
    elif band(h) and not out(r['utc']) and r['kind']!='cap':
        t=T(r['utc'])
        if flat(t-r['wall']-12,t+2): B[band(h)][r['kind']+' s'].append(r['wall']); r['kind']=='compile' and B[band(h)]['compile cpu s'].append(r['cpu'])
for k in('3-4','5-7','10-13'):
    b=B[k]; print(k,'builders, mean',round(st.mean(b['held']),1),';',round(sum(b['min'])),'min;',len(b['compile s']),'compiles;',{a:round((st.median if a.endswith(' s') else st.mean)(v),2) for a,v in b.items() if a not in('min','held')})
    if b['compile s']: print('    compile: quarter to quarter',[round(x,1) for x in st.quantiles(b['compile s'],n=4)],'; builders over compile time:',round(st.mean(b['held'])/st.median(b['compile s']),2))
