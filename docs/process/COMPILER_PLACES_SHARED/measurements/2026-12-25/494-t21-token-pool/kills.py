# memguard's notices in this project's transcripts: distinct (day, clock, killed). argv: transcript root
import sys,os,re,json,subprocess
from datetime import datetime,timedelta
root=sys.argv[1]
rx=re.compile(r'MEMGUARD at (\d\d:\d\d): .{0,400}?memguard killed ([^\"]{1,60}?) in the (\S+) container \(([\d.]+) GB\)')
ts=re.compile(r'"timestamp":"([^"]+)"')
seen={}
p=subprocess.Popen(['bash','-c','find "$0" -name "*.jsonl" -newermt "2026-12-16" -print0 | xargs -0 grep -haF "MEMGUARD at "',root],stdout=subprocess.PIPE,text=True,errors='replace')
for l in p.stdout:
    t=ts.search(l)
    if not t:continue
    t0=datetime.strptime(t[1][:19],'%Y-%m-%dT%H:%M:%S')
    for m in rx.finditer(l):
        loc=t0-timedelta(hours=5)
        at=loc.replace(hour=int(m[1][:2]),minute=int(m[1][3:]),second=0)
        if at>loc+timedelta(minutes=2):at-=timedelta(days=1)
        if loc-at>timedelta(minutes=30):continue   # quoted later, not a live notice
        k=((at+timedelta(hours=5)).isoformat()[:16]+'Z',m[2],m[3],m[4]);seen[k]=seen.get(k,0)+1
for k in sorted(seen):print(*k,seen[k])
