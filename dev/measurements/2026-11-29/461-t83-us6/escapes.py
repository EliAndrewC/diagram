#!/usr/bin/env python3
"""461 T83 part 2: each brief of the window beside its verdict (analyze.py's rows) and the SCHED_OK escapes of the guard log.

    python3 -I escapes.py <rows.jsonl> <since> <cut> <sched.jsonl>

<sched.jsonl> is the guard log's `make` `sched-ok` escapes (~/.claude/guard-log/*.json, rule `sched-ok`), one a line.
An escape is the brief's where it is within 3 s of the brief's row. Each ground is read from the escape's text: the pick it names
(its first two words), then what it says. Figures are given for [since, cut) - T31's window - and from cut on.
"""
import collections
import datetime as dt
import json
import sys


def t(s):
    return dt.datetime.strptime(s, "%Y-%m-%dT%H:%M:%SZ")


def ground(d):
    pick = " ".join(d.split()[:2])
    if not pick.split()[-1].startswith("T"):
        return "(no pick named)", "not a departure's ground: " + d[:70]
    if pick == "461 T157" or "settings.json" in d.split(";")[0]:
        return pick, "waits on the GM: it edits ~/.claude/settings.json, his to approve"
    if pick == "461 T159":
        return pick, "the GM's: it raises the builder count past the memguard cap"
    if pick == "461 T162":
        return pick, "its own brief is refused by the sizing rule (too large a measurement for one brief)"
    if "built and on main" in d:
        return pick, "built and on main, owed only its tick (ticks are the develop-to-main tier's)"
    if "not-to-build" in d:
        return pick, "measured not-to-build in its plan section, superseded"
    return pick, d[:80]


def main():
    rows_p, since, cut, sched_p = sys.argv[1:5]
    rows = [json.loads(l) for l in open(rows_p)]
    esc = [e for e in map(json.loads, open(sched_p)) if e["utc"] >= since]
    used = set()
    for r in rows:
        r["escape"] = None
        for i, e in enumerate(esc):
            if i not in used and abs((t(e["utc"]) - t(r["utc"])).total_seconds()) <= 3:
                r["escape"] = ground(e["detail"])
                used.add(i)
                break
    for part, sel in (("[%s, %s)" % (since, cut), lambda r: r["utc"] < cut), ("[%s, end]" % cut, lambda r: r["utc"] >= cut)):
        rs = [r for r in rows if sel(r)]
        print(f"== {part}: {len(rs)} briefs (a free tree given each)")
        print("  verdicts:", dict(collections.Counter(r["verdict"] for r in rs)))
        dep = [r for r in rs if r["verdict"] == "departure"]
        print(f"  departures: {len(dep)}; with an escape: {sum(1 for r in dep if r['escape'])}; with none: "
              f"{sum(1 for r in dep if not r['escape'])}")
        for (pick, g), n in sorted(collections.Counter(r["escape"] for r in dep if r["escape"]).items()):
            span = [r["utc"] for r in dep if r["escape"] == (pick, g)]
            print(f"    {n:3d}  pick {pick}: {g}  ({min(span)[11:16]}Z-{max(span)[11:16]}Z)")
        for r in dep:
            if not r["escape"]:
                print(f"    none: {r['utc']} {r['briefed'][:70]} ({r['kind']} {r['repair']}) below the pick {r['pick']} ({r['pick_why']})")
        other = [r for r in rs if r["verdict"] != "departure" and r["escape"]]
        print(f"  escapes on a brief that is no departure in the replay: {len(other)}",
              dict(collections.Counter(r["escape"][0] + " - " + r["verdict"] for r in other)))
    left = [esc[i] for i in range(len(esc)) if i not in used]
    print(f"== escapes with no brief row within 3 s (a refused or repeated brief, or another command): {len(left)}")
    for (pick, g), n in sorted(collections.Counter(ground(e["detail"]) for e in left).items()):
        print(f"    {n:3d}  pick {pick}: {g}")
    print(f"== every escape since {since}: {len(esc)}")
    for (pick, g), n in sorted(collections.Counter(ground(e["detail"]) for e in esc).items()):
        print(f"    {n:3d}  pick {pick}: {g}")


if __name__ == "__main__":
    main()
