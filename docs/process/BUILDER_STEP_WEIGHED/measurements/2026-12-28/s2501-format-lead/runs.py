#!/usr/bin/env python3
# S2501: the format step of each `make builder-checks` run of a day, from the event log: the lead (the last other line's end to the first
# format line's start), the formatting (first start to last end) and the tail (to the next tool's start), by the hour of UTC, and the
# runs that were red.  python3 -I runs.py <the log> <YYYY-MM-DD>
import collections, json, sys
from datetime import datetime
from statistics import mean, median

log, day = sys.argv[1:]
at = lambda s: datetime.fromisoformat(s.replace("Z", "+00:00")).timestamp()
runs = collections.defaultdict(lambda: ([], []))
for line in open(log, encoding="utf-8", errors="replace"):
    if '"make":"builder-checks"' not in line or f'"t0":"{day}' not in line:
        continue
    row = json.loads(line)
    if row["ev"] == "Phase" and "run" in row:
        runs[row["run"], row["clone"]][row["step"] == "format"].append((at(row["t0"]), at(row["t1"]), row["code"], row["step"]))
hours, reds, told, lines = collections.defaultdict(list), 0, 0, 0
for other, fmt in runs.values():
    if not fmt:
        continue
    told += 1
    lines += len(fmt)
    reds += any(f[2] for f in fmt)
    began, ended = min(f[0] for f in fmt), max(f[1] for f in fmt)
    before = [o[1] for o in other if o[1] <= began + 0.001]
    after = [o[0] for o in other if o[3] == "tool-start" and o[0] >= ended - 0.001]
    if before and after:
        hours[int(began // 3600 % 24)].append((began - max(before), ended - began, min(after) - ended))
print(f"{day}: {told} runs with a format line, {reds} of them red, {lines / max(told, 1):.2f} such lines a run")
print("hour runs | mean lead, formatting, tail | median whole | sum")
rows = sorted(hours.items()) + [("all", [r for h in hours.values() for r in h]), ("16+", [r for h, v in hours.items() if h >= 16 for r in v])]
for hour, got in rows:
    if got:
        lead, span, tail = (mean(r[i] for r in got) for i in range(3))
        print(f"{hour!s:>4} {len(got):4} | {lead:5.2f} {span:5.2f} {tail:5.2f} | {median(sum(r) for r in got):5.2f} | {sum(map(sum, got)) / 60:.1f} min")
