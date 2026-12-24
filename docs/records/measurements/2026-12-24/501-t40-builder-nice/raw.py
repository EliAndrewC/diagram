import sys,importlib,io,contextlib,datetime as D,statistics as st; sys.path.insert(0,__file__.rsplit('/',1)[0])
with contextlib.redirect_stdout(io.StringIO()): d=importlib.import_module('matched')
W=d.W
for m in('check-tier','builder-checks'):
    B=d.rows('build',m,W[1][1],W[1][2]);A=d.rows('build',m,W[3][1],W[3][2]);f=d.fit(B,A,True); print('8 v 8 raw build',m,d.pc(f[0]),'keys',f[2],f[3])
a,b=d.an.ts('2026-12-22T09:01:00+00:00'),d.an.ts('2026-12-22T12:03:00+00:00')
s=[x for x in d.an.sa if a<=x[0]<=b]; g=[(y[0]-x[0],x[0]) for x,y in zip(s,s[1:]) if y[0]-x[0]>60]
print('samples',len(s),'gaps >60s',[(round(q/60,1),D.datetime.fromtimestamp(t,D.UTC).strftime('%H:%M')) for q,t in g])
