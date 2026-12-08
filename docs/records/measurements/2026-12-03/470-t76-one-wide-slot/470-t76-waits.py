"""470 T76: what the workspace coverage build's hold of BOTH wide slots costs other trees - the `slot-wait` seconds of every other
tree and make that overlap a workspace `cover-build` span (10+ crates), from the event logs' Phase lines, after 470 T48 reached
the lane (FROM). Usage: python3 -I 470-t76-waits.py <events dir> FROM [TO]"""
import datetime as dt, glob, json, sys
ev, lo = sys.argv[1], sys.argv[2]
hi = sys.argv[3] if len(sys.argv) > 3 else "9999"
ts = lambda u: dt.datetime.strptime(u[:19], "%Y-%m-%dT%H:%M:%S").replace(tzinfo=dt.timezone.utc).timestamp() + float("0" + u[19:23] if u[19:20] == "." else 0)
seen, builds, waits = set(), [], []
for f in glob.glob(ev + "/*.jsonl"):
    for line in open(f, errors="replace"):
        if '"Phase"' not in line:
            continue
        try:
            r = json.loads(line)
        except ValueError:
            continue
        if r.get("ev") != "Phase" or "t0" not in r or not (lo <= r["t0"] <= hi) or r.get("scratch"):
            continue
        k = (r["step"], r["t0"], r.get("clone"), r.get("make"))
        if k in seen:
            continue
        seen.add(k)
        if r["step"] == "cover-build" and len(r.get("crates") or []) >= 10 and "worktrees/b3" not in (r.get("clone") or ""):
            builds.append((ts(r["t0"]), ts(r["t1"]), r.get("clone"), r.get("make"), r["t0"]))
        elif r["step"] == "slot-wait":
            waits.append((ts(r["t0"]), ts(r["t1"]), r.get("clone"), r.get("make")))
tot_hold = tot_wait = 0.0
print("%-24s %-40s %7s %9s %6s" % ("the build's t0", "tree", "held s", "waited s", "waits"))
for a, b, clone, make, t0 in sorted(builds):
    over = [(max(a, wa), min(b, wb)) for wa, wb, c, m in waits if wa < b and wb > a and (c, m) != (clone, make)]
    w = sum(y - x for x, y in over)
    tot_hold += b - a; tot_wait += w
    print("%-24s %-40s %7.1f %9.1f %6d" % (t0[:23], (clone or "?")[-40:], b - a, w, len(over)))
print("builds %d; held %.1f min; other trees' slot-wait inside them %.1f min" % (len(builds), tot_hold / 60, tot_wait / 60))
allw = sum(wb - wa for wa, wb, c, m in waits)
print("every slot-wait in the window: %d waits, %.1f min" % (len(waits), allw / 60))
