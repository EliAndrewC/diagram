"""Past looks at process changes judged again with the machine's load beside each clock time (S2292).

Usage: python3 -I past_looks.py <looks.jsonl lines of staging> <load.tsv>
  looks: git grep -h '"look"' staging -- 'docs/process/*/measurements/looks.jsonl'
  load:  jq over l7r-events/samples/mem-samples*.jsonl: utc, own.cpu_some[1], own.io_full[1], own.mem_full[1], sorted
Same rule as rust/gate/crates/process_checks/src/checks/process_idents/looks/clock.rs and lane_facts/src/machine_load.rs.
"""
import bisect, datetime, json, re, statistics, sys

DOUBLES, MOVES, DIFFERS, TRUSTED = 12.0, 1.1, 1.25, 2.24
TIMES = re.compile(r"\b(seconds?|minutes?|min|ms)\b|[0-9] ?s\b|-s \(|-min \(", re.I)
ts = lambda s: datetime.datetime.fromisoformat(s.replace("Z", "+00:00")).timestamp()
rows = [l.split("\t") for l in open(sys.argv[2])]
at = [ts(r[0]) for r in rows]


def cpu(a, b):
    part = rows[bisect.bisect_left(at, a):bisect.bisect_left(at, b)]
    return statistics.mean(float(r[1]) for r in part) if part else None


looks, clocks, seen = 0, 0, {}
for line in open(sys.argv[1]):
    r = json.loads(line)
    looks += 1
    start, now = ts(r["start"]), ts(r["utc"])
    for name, f in r["figures"].items():
        text = f.get("figure") or f.get("by_hand", "")
        timed = TIMES.search(text)
        if name == "used" or not (timed or text.startswith("SLOWEST")):
            continue
        clocks += 1
        before, since = cpu(2 * start - now, start), cpu(start, now)
        times = (1 + since / DOUBLES) / (1 + before / DOUBLES) if before is not None and since is not None else None
        moved = times is not None and (times >= MOVES or times <= 1 / MOVES)
        verdict = f["stands"]
        if moved and verdict in ("missed", "good"):
            line, past = (f["above"], "missed") if "above" in f else (f["below"], "good")
            then = f["value"] / times
            crossed = then <= line * DIFFERS if times > 1 else then >= line / DIFFERS
            crossed = crossed or not 1 / TRUSTED <= times <= TRUSTED
            if crossed and (verdict == past) == (times > 1) and not (verdict == "missed" and r["look"] == 3):
                verdict = "cannottell"
        kind = "tool" if f.get("target") else "by hand"
        c = seen.setdefault(kind, [0, 0, 0])
        c[0] += 1
        c[1] += moved
        c[2] += verdict != f["stands"]
        if kind == "tool":
            print(r["utc"], r["task"], "look", r["look"], name, f["value"], f["stands"], "->", verdict, "load %.1f -> %.1f, times %.2f" % (before, since, times))
print("looks", looks, "clock figures", clocks)
for kind, (n, moved, other) in seen.items():
    print(f"{kind}: {n} clock figures, load moved past {MOVES}: {moved}, judged otherwise: {other}")
