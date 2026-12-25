# samples /proc/locks for the state's lock file every 20 ms: takes no lock itself
import os,time,re
ino=os.stat('/diagram/.git/checks-open.lock').st_ino
end=time.time()+150;n=held=wait=0;mx=0;cur=None;spans=[]
size=set()
while time.time()<end:
  L=[l for l in open('/proc/locks') if re.search(r':%d\s'%ino,l)]
  h=[l.split()[4] for l in L if '->' not in l]; w=sum('->' in l for l in L)
  n+=1;held+=bool(h);wait+=w>0;mx=max(mx,w)
  pid=h[0] if h else None
  if pid!=(cur and cur[0]):
    if cur: spans.append(time.time()-cur[1])
    cur=(pid,time.time()) if pid else None
  time.sleep(.02)
spans.sort()
print('samples',n,'held',held,'with waiters',wait,'max waiters',mx,'holds',len(spans),'med/max s',spans and (round(spans[len(spans)//2],3),round(spans[-1],3)))
print('state now', os.stat('/diagram/.git/checks-open.json').st_size)
