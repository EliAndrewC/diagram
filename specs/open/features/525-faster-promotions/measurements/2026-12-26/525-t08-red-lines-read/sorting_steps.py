#!/usr/bin/env python3
"""What the "sorting out" of a failed promotion is made of (525 T08): its seconds by the two log rows they lie between.

Run: python3 -I sorting_steps.py [--each]   (read-only; the parts and the window are those of 525 T06's after_failure.py)
"""
import collections, os, statistics, sys

HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, os.path.join(HERE, os.pardir, os.pardir, "2026-12-25", "525-t06-after-a-failure"))
sys.dont_write_bytecode = True
import after_failure as A

PART = "sorting out, between steps"


def main():
    lane, red, tips, subjects, hand = A.load()
    sp, fails = A.spans(lane, red, tips, subjects)
    moves = sorted([A.sec(r["utc"]) for r in lane if r["event"] == "moved" and not r.get("prefix")] + hand)
    ends = {}
    for f in fails:
        end = next((m for m in moves if m > f["at"]), None)
        if end is not None:
            ends.setdefault(end, []).append(f["at"])
    pieces = [(s, e) for end, at in ends.items() for p, s, e in A.spans_to_parts(min(at), end, sp) if p == PART]
    # the locks' rows and the builders' are of no step
    aside = ("lock-wait", "lock-waited", "rebuild", "rebuilt", "move", "promoted", "direct", "kept")
    rows = [(A.sec(r["utc"]), r) for r in lane if r["event"] not in aside]
    out = collections.defaultdict(list)
    name = lambda r: r["event"] + (" of a part" if r.get("prefix") else "")
    for s, e in pieces:
        a = [r for t, r in rows if t <= s][-1]
        b = next(r for t, r in rows if t >= e)
        out[f"{name(a)} > {name(b)}"].append((e - s, A.iso(s), b.get("id") or b.get("batch")))
    print(f"{PART}: {sum(e - s for s, e in pieces) / 60:.1f} min in {len(pieces)} pieces")
    for k, v in sorted(out.items(), key=lambda x: -sum(y[0] for y in x[1])):
        x = [y[0] for y in v]
        print(f"{k:32}{len(v):4}  sum {sum(x) / 60:6.1f} min  median {statistics.median(x):5.0f} s  largest {max(v)}")
        if "--each" in sys.argv:
            for y in sorted(v, reverse=True)[:6]:
                print("    ", y)


main()
