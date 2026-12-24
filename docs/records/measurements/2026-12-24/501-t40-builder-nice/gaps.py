import pickle,datetime as D
u,sa,runs=pickle.load(open('/tmp/501-t40-d.pkl','rb'))
for r in runs:
    e=D.datetime.fromisoformat(r['utc'].replace('Z','+00:00')).timestamp();a=e-r['minutes']*60
    if r['minutes']<40 or r['utc']<'2026-12-20T15':continue
    s=[a]+[x[0] for x in sa if a<=x[0]<=e]+[e]; print(r['utc'],r['id'],r['minutes'],'min; longest gap in the samples',round(max(y-x for x,y in zip(s,s[1:]))/60,1),'min')
