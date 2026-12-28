# How well a task's cost is known at filing: kind's median, and two readers' bands, against the minutes it took; and filed against finished.
import json,statistics as st,collections,math
import warnings; warnings.filterwarnings('ignore')
R=json.load(open('rows.json')); M=json.load(open('mine.json')); S=json.load(open('sample.json'))
c=lambda x: x['min'] if x['min']<=240 else x['tok']/1e6/0.202
d=[x for x in R.values() if 'done'in x and x.get('min')]
med={k:st.median(c(x) for x in d if x['kind']==k) for k in {x['kind'] for x in d}}; al=st.median(c(x) for x in d)
e=lambda p:sum(abs(math.log(max(c(x),1)/p(x)))<=math.log(2) for x in d)/len(d)
print('within 2x of what it took: one median for all %.2f, the kind\'s median %.2f, of %d'%(e(lambda x:al),e(lambda x:med[x['kind']]),len(d)))
b=lambda m:'S' if m<20 else 'M' if m<=60 else 'L'
r2=dict(S2215='3L',S2299='2L',S2212='2M',S1524='2L',S1749='2L',S1606='1S',S2286='2L',S1768='1M',S2309='3L',S1795='0S',S1608='1S',S2083='2M')
rb=dict(S149='CM',S1902='CS',S1814='CS',S2028='BS',S1766='CS',S1482='BM',S2216='CM',S1442='CS')
ids=S['speed']+S['closedbugs']; two={**r2,**rb}
print('cost band: readers agree',sum(M['cost'][i]==two[i][1] for i in ids),'mine right',sum(M['cost'][i]==b(c(R[i])) for i in ids),'theirs right',sum(two[i][1]==b(c(R[i])) for i in ids),'of',len(ids))
print('saving band agree',sum(str(M['save'][i])==two[i][0] for i in S['speed']),'of 12; severity agree',sum(M['sev'][i]==two[i][0] for i in S['closedbugs']),'of 8')
sb=lambda w:0 if w<5 else 1 if w<20 else 2 if w<=100 else 3
came=dict(S2286=25,S1768=20,S1795=14,S2083=14); 
said={i:float(R[i]['benefit'].split()[0]) for i in S['speed']}
print('said band vs readers',[(i,sb(said[i]),M['save'][i],r2[i][0],sb(came[i]) if i in came else '') for i in S['speed']])
for a,z in(('2026-12-25T22:00:00Z','2026-12-26T14:00:00Z'),('2026-12-26T14:00:00Z','2026-12-27T14:00:00Z'),('2026-12-27T14:00:00Z','2026-12-28T00:00:00Z'),('2026-12-28T00:00:00Z','2026-12-28T14:34:00Z')):
    print(a,z,'filed',sum(a<=x['filed']<z for x in R.values()),'finished',sum(a<=x.get('done','')<z for x in R.values()))
w=[x for x in R.values() if '2026-12-25T22:00:00Z'<=x['filed']]
print('filed in the window',len(w),'started in it',sum('start'in x for x in w),'never',sum('start' not in x and bool(x.get('open')) for x in w))
fromtask=[x for x in d if x['done']>='2026-12-25T22:00:00Z']; print('median cost of all',round(al,1),{k:round(v) for k,v in med.items()})
