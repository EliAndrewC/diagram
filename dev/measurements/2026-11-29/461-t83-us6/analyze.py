#!/usr/bin/env python3
"""461 T83: read replay.py's rows - each brief beside the policy's pick in the world rebuilt before it.

    python3 -I analyze.py <replay.jsonl> <form461> [--ready <replay-classes-struck.jsonl>] [--json OUT]

<form461> is `all` (part 1, SC-007's hypothetical `461 all`) or `share` (part 2, the record as it stood: no feature line).
461 T243: a pick that is an owed repair ranks above every class (today's `rank_of`); the perf class's own order by benefit (461
T220, `departs_from`'s key.1) is NOT modeled, so a perf brief below a perf pick of larger benefit reads as a tie-break here.
A brief MATCHES the pick where it shares a task of the pick's feature (`departs_from`'s first test); else it is a DEPARTURE where
its own (class, form) ranks below the pick's - `departs_from`'s steps 1 and 2, the classes perf, bugfix, none, and the forms all
before share - and a TIE-BREAK difference where they are equal (steps 3-5, the tooling's own order, no words of the GM's).
`--ready` reads a second replay of the same briefs with `class none`: where its pick is 461's, a 461 task stood ready.
"""
import collections
import json
import re
import subprocess
import sys

CLONE = "/diagram/.clones/diagram-backlog"
PERF = re.compile(r"^(?:\[[^\]\n]*\] +)*\[perf\](?: |$)")


def bugfix(title):
    rest = title
    while rest.startswith("["):
        tag, sep, after = rest[1:].partition("]")
        if not sep or not (after == "" or after.startswith(" ")):
            return False
        if tag == "bugfix":
            return True
        rest = after.lstrip(" ")
    return False


_dirs, _files = {}, {}


def feature_dir(sha, key):
    if sha not in _dirs:
        names = subprocess.check_output(["git", "-C", CLONE, "ls-tree", "--name-only", sha, "specs/"], text=True).split()
        _dirs[sha] = sorted(names)
    for n in _dirs[sha]:
        if re.match(r"specs/(\d+)", n) and re.match(r"specs/(\d+)", n).group(1) == key:
            return n
    return None


def show(sha, path):
    k = (sha, path)
    if k not in _files:
        p = subprocess.run(["git", "-C", CLONE, "show", f"{sha}:{path}"], capture_output=True, text=True)
        _files[k] = p.stdout if p.returncode == 0 else ""
    return _files[k]


def class_of(sha, key, tasks):
    """0 perf, 1 bugfix, 2 none: a member's open box, as `asked` reads it (a task with no open box is in no class)."""
    d = feature_dir(sha, key)
    if not d:
        return 2
    text, plan = show(sha, d + "/tasks.md"), show(sha, d + "/plan.md")
    best = 2
    for t in tasks:
        m = re.search(rf"(?m)^\s*- \[ \] {t} (.*)$", text)
        if not m:
            continue
        title = m.group(1)
        if PERF.match(title) or re.search(rf"(?m)^### {t} Performance checklist\b", plan):
            best = min(best, 0)
        elif bugfix(title):
            best = min(best, 1)
    return best


def ids(detail):
    key, _, rest = detail.partition(" ")
    out = []
    for t in re.split(r"[ ,]+", rest):
        if ":" in t:
            k, t = t.split(":", 1)
            out.append((k, t))
        elif re.fullmatch(r"T\d+", t):
            out.append((key, t))
    return key, out


def pick_of(out):
    for line in out.split("\n"):
        if not line.startswith("builder-next: ") or line.startswith("builder-next: passed over") or " builders in flight" in line:
            continue
        m = re.match(r"builder-next: (\d+) ([T\d,]+)", line)
        if not m:
            # 461 T243: a repair whose entry names no feature prints its tasks as `<f>:T<n>` after an empty key
            # (`builder-next:  464:T55 (repair r52)`); the first item's feature is the pick's
            m2 = re.match(r"builder-next: +(\d+):(T\d+(?:,(?:\d+:)?T\d+)*)", line)
            if not m2:
                return None
            m = m2
        why, at = "", line.find("the scheduling policy's pick (")
        if at >= 0:
            depth, start = 0, at + len("the scheduling policy's pick (") - 1
            for i in range(start, len(line)):
                depth += {"(": 1, ")": -1}.get(line[i], 0)
                if depth == 0:
                    why = line[start + 1:i]
                    break
        # 461 T243: an owed repair ranks first of all (policy.rs `rank_of`, key 0, 461 T234), so a pick that is one is class -1
        # here and every brief not sharing its task departs from it, as `departs_from` reads it
        c = -1 if "an owed repair (" in why else 0 if "class perf" in why else 1 if "class bugfix" in why else 2
        tier = 1 if "all:" in why else 0 if "its guarantee" in why else 3 if "uncontended" in why else 2
        return {"key": m.group(1), "tasks": [t.split(":")[-1] for t in m.group(2).split(",") if t], "why": why, "class": c, "tier": tier,
                "repair": "(repair r" in line}
    return None


def main():
    a = sys.argv[1:]
    src, form = a[0], a[1]
    ready_src = a[a.index("--ready") + 1] if "--ready" in a else None
    dest = a[a.index("--json") + 1] if "--json" in a else None
    ready = {}
    if ready_src:
        for line in open(ready_src):
            r = json.loads(line)
            p = pick_of(r["out"])
            ready[(r["brief"]["utc"], r["brief"]["tree"])] = p
    rows, tally, cls = [], collections.Counter(), ["perf", "bugfix", "none", "repair"]   # cls[-1]: 461 T243's repair pick
    for line in open(src):
        r = json.loads(line)
        b, sha = r["brief"], r["commit"]
        p = pick_of(r["out"])
        key, members = ids(b["detail"])
        # a fix-up (or any bundle across features) is asked member by member: its best member's rank is no departure's test,
        # its worst is (departs_from asks each member alone and refuses on the first below the pick)
        ranks = []
        for k, t in members:
            c = class_of(sha, k, [t])
            tier = 1 if (form == "all" and k == "461") else 2
            ranks.append((c, tier, k, t))
        worst = max(ranks)[:2] if ranks else (2, 2)
        a_class = min(x[0] for x in ranks) if ranks else 2
        if p is None:
            verdict = "no pick"
        elif any(k == p["key"] and t in p["tasks"] for k, t in members):
            verdict = "match"
        elif any((x[0], x[1]) > (p["class"], p["tier"]) for x in ranks):
            verdict = "departure"
        else:
            verdict = "tie-break"
        rd = ready.get((b["utc"], b["tree"]))
        row = {"utc": b["utc"], "tree": b["tree"].rsplit("-", 1)[-1], "briefed": b["detail"], "kind": b.get("kind"),
               "repair": b.get("repair", ""), "sched_ok": b.get("sched_ok", ""), "briefed_class": cls[a_class],
               "briefed_worst": f"{cls[worst[0]]}/{worst[1]}",
               "pick": f"{p['key']} {','.join(p['tasks'])}" if p else "", "pick_why": p["why"] if p else "",
               "pick_class": cls[p["class"]] if p else "", "verdict": verdict,
               "ready461": (rd is not None and rd["key"] == "461") if ready_src else None,
               "ready_pick": f"{rd['key']} {','.join(rd['tasks'])}" if rd else ""}
        rows.append(row)
    if dest:
        with open(dest, "w") as f:
            for row in rows:
                f.write(json.dumps(row) + "\n")
    n = len(rows)
    print(f"source {src}, form of 461: {form}, briefs: {n}")
    by = collections.Counter(r["briefed"].split()[0] for r in rows)
    print("briefs by feature:", dict(sorted(by.items())))
    print("picks by class:", dict(collections.Counter(r["pick_class"] for r in rows)))
    print("picks by feature:", dict(collections.Counter(r["pick"].split()[0] if r["pick"] else "-" for r in rows)))
    print("verdicts:", dict(collections.Counter(r["verdict"] for r in rows)))
    print("verdicts by briefed feature:")
    for f in sorted(by):
        print(" ", f, dict(collections.Counter(r["verdict"] for r in rows if r["briefed"].split()[0] == f)))
    print("verdicts, briefs with SCHED_OK:", dict(collections.Counter(r["verdict"] for r in rows if r["sched_ok"])))
    print("verdicts, briefs without SCHED_OK:", dict(collections.Counter(r["verdict"] for r in rows if not r["sched_ok"])))
    if ready_src:
        stood = [r for r in rows if r["ready461"]]
        print(f"a 461 task stood ready (classes struck, the pick is 461's): {len(stood)} of {n}")
        bad = [r for r in stood if r["pick_class"] == "none" and not r["pick"].startswith("461 ")]
        print(f"  of them, the pick neither 461's nor class work: {len(bad)}")
        print("  of them, the pick:", dict(collections.Counter("class " + r["pick_class"] if r["pick_class"] != "none"
                                                              else "461" for r in stood)))
        print("  of them, the brief:", dict(collections.Counter(r["briefed"].split()[0] + " " + r["verdict"] for r in stood)))
        notready = [r for r in rows if not r["ready461"]]
        print(f"no 461 task ready: {len(notready)}; the brief:",
              dict(collections.Counter(r["briefed"].split()[0] + " " + r["verdict"] for r in notready)))
    print("departures:")
    for r in rows:
        if r["verdict"] == "departure":
            print(f"  {r['utc']} {r['tree']} briefed {r['briefed'][:60]} ({r['briefed_worst']}, {r['kind']}{' ' + r['repair'] if r['repair'] else ''})"
                  f" | pick {r['pick'][:50]} ({r['pick_why']})" + (f" | SCHED_OK {r['sched_ok'][:90]}" if r["sched_ok"] else ""))


if __name__ == "__main__":
    main()
