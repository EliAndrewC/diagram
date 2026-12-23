import json,time,os,collections
p='/diagram/.git/checks-open.json'
t=time.perf_counter();b=open(p,'rb').read();r=time.perf_counter()-t
t=time.perf_counter();d=json.loads(b);j=time.perf_counter()-t
print('bytes',len(b),'read_ms',r*1e3,'py parse_ms',j*1e3)
for k,v in sorted(d.items(),key=lambda x:-len(json.dumps(x[1]))): print(k,len(json.dumps(v)),len(v) if hasattr(v,'__len__') else v)
rows=[l.rstrip('\n').split('\t') for l in open(os.path.expanduser('~/.claude/guard-log/stop-timing.tsv'))]
s=[(x[0],float(x[3]),x[4],x[5] if len(x)>5 else '') for x in rows if len(x)>3 and x[1]=='PostToolUse' and x[2]=='checks-hooks']
print('rows all',len(s),s[0][0],s[-1][0])
h=collections.defaultdict(list)
for a in s: h[a[0][:13]].append(a[1])
for k in sorted(h)[-30:]:
  v=sorted(h[k]);print(k,len(v),'sum %.1f med %.3f p90 %.2f max %.1f'%(sum(v),v[len(v)//2],v[int(len(v)*.9)],v[-1]))
