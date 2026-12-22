#!/usr/bin/env python3
"""461 T35: what ran at the memory and load maxima - the Phase lines open at each instant, by tree. python3 t35-episodes.py"""
import collections, datetime as D, glob, json
GIT = "/diagram/.clones/diagram-backlog/.git"
ts = lambda s: D.datetime.fromisoformat(s.replace("Z", "+00:00")).timestamp()
ph = []
for f in glob.glob(GIT + "/l7r-events/46[12]-*.jsonl") + glob.glob(GIT + "/l7r-events/451-*.jsonl") + glob.glob(GIT + "/l7r-events/_unassigned.jsonl"):
    for raw in open(f, "rb"):
        if b'"Phase"' in raw:
            try:
                j = json.loads(raw.replace(b"\0", b""))
                ph.append((ts(j["t0"]), ts(j["t1"]), j.get("clone", "").split("/")[-1], j.get("make"), j.get("step"), ",".join(c.split("/")[-1] for c in j.get("crates", []))[:40], j.get("scratch")))
            except (ValueError, KeyError):
                pass
for label, at in (("anon 8.43 GiB, rustc 46", "2026-11-28T04:00:30Z"), ("anon 8.97 GiB, rustc 60 (cold)", "2026-11-28T14:08:00Z"), ("anon 7.61 GiB (warm, analyzer)", "2026-11-28T16:11:00Z"), ("load1 607", "2026-11-28T02:21:00Z"), ("load1 186", "2026-11-28T17:55:00Z")):
    t = ts(at)
    print(f"{label}, Phase lines spanning {at} +-90 s (those of 5 s or more):")
    c = collections.Counter()
    for a, b, tree, mk, step, crates, scratch in ph:
        if a <= t + 90 and b >= t - 90 and b - a >= 5 and step not in ("end",):
            c[(tree, mk, step, crates, bool(scratch))] += 1
    for k, n in sorted(c.items()):
        print("   ", n, k)
