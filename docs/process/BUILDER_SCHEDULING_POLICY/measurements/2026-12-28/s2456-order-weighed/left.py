# What is not started at the end, by order, and how the savings said are spread.
import warnings; warnings.filterwarnings('ignore')
import replay as r, final as f, json
T=r.T
for n in('the candidate','the order that stands'):
    s=f.res[n][0]; print(n,'not started:',{g:'%d of %d'%(sum(i not in s for i in v),len(v)) for g,v in (('neither bug nor saving',[i for i in T if not T[i]['bug'] and not T[i]['text']]),('bug D',[i for i in T if T[i]['sev']=='D']),('saving',[i for i in T if T[i]['text']]))})
b=[r.said(x) for x in r.R.values() if r.said(x)]; print('savings said',len(b),'at 60 or more',sum(x>=60 for x in b),'marked a guess',sum('guess' in (x['benefit'] or '').lower() for x in r.R.values() if r.said(x)))
p=[x for x in T.values() if x['perf']]; print('speed-ups',len(p),'with no saving said',sum(not x['said'] for x in p))
print('minutes of builders in the window',round(sum(x['cost'] for x in T.values() if x['start'])))
sv=[x for x in T.values() if x['text']]; w=[(r.F(x['start'] or r.T1)-r.F(x['f']),x['id']) for x in sv]
print('savings waiting over 50 tasks for a start',sum(a>50 for a,_ in w),'of',len(w),'of them filed in the window',sum(a>50 and T[i]['filed']>r.T0 for a,i in w),'of',sum(x['filed']>r.T0 for x in sv))
for d in(r.T0,'2026-12-26T14:00:00Z','2026-12-28T00:00:00Z',r.T1): print(d,'savings standing unstarted',sum(x['f']<=d and (x['start'] or '9')>d for x in sv))
s=[(r.F(x['start'] or r.T1)-r.F(x['f'])) for x in T.values() if x['sev']=='B']; print('serious bugs over 50',sum(a>50 for a in s),'of',len(s))
