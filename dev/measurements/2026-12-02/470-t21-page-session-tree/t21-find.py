import glob,os,json,sys
out=[]
for f in glob.glob('/home/agent/.claude/projects/*/*.jsonl'):
    try:
        with open(f,'rb') as h: head=h.read(20000).decode('utf8','replace')
    except Exception: continue
    if 'You are a fresh session started to do the work ONE brief' in head:
        cwd=''
        for line in head.splitlines():
            try: r=json.loads(line)
            except Exception: continue
            if r.get('cwd'): cwd=r['cwd']; break
        out.append((os.path.getmtime(f),f,cwd,os.path.getsize(f)))
out.sort()
import time,collections
print(len(out))
print(collections.Counter(c for _,_,c,_ in out))
for m,f,c,s in out[-5:]: print(time.strftime('%Y-%m-%d %H:%M',time.gmtime(m)),c,s,f)
print('first',time.strftime('%Y-%m-%d',time.gmtime(out[0][0])))
by=collections.Counter(time.strftime('%Y-%m-%d',time.gmtime(m)) for m,*_ in out)
print(sorted(by.items())[-12:])
json.dump([[m,f,c] for m,f,c,_ in out],open(sys.argv[1],'w'))
