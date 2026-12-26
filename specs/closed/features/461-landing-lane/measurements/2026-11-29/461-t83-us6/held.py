#!/usr/bin/env python3
"""461 T83: builder trees held, time-weighted, over [since, until), from the pool log's take/release rows (the lane's and the
correctness tier's reserved trees left out, as T31's copy of D12's script does).   python3 -I held.py <since> <until>"""
import datetime as dt, json, sys
T = lambda s: dt.datetime.strptime(s, "%Y-%m-%dT%H:%M:%SZ")
since, until = sys.argv[1], sys.argv[2]
held, last, area = {}, None, 0.0
for line in open("/diagram/.clones/diagram-backlog/.git/builder-pool.log"):
    r = json.loads(line)
    u, tr = r["utc"], r.get("tree", "")
    if tr.endswith(("-land", "-check")) or r["event"] not in ("take", "release", "adopt"):
        continue
    if u >= until:
        break
    if u >= since:
        a = max(T(since), last) if last else T(since)
        area += sum(held.values()) * (T(u) - a).total_seconds()
        last = T(u)
    held[tr] = 1 if (r["event"] == "take" and r["detail"] != "free") else 0
a = max(T(since), last) if last else T(since)
area += sum(held.values()) * (T(until) - a).total_seconds()
print(f"{since} to {until}: {area / (T(until) - T(since)).total_seconds():.2f} builder trees held, time-weighted")
