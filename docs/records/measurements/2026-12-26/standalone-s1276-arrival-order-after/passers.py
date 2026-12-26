"""Who passed the long waits: spread.py's waits (the same lines, the same bands), each told by the build it was for.

    python3 passers.py <from UTC> <to UTC>

A wait ends as its run takes its first compiler token: the `Token` line of its tree nearest the wait's end, 3 s either side, names the
token and the process. That process's next `Hold` line names the slot its build then ran in: `small` the short lane, `critical` the critical slot, `wide`,
`room` and `overflow` any other. The marks go back to 2026-12-22T13:16Z. No line says whether a build was a prioritized task's.
"""
import collections, glob, json, os, re, statistics, subprocess, sys
from datetime import datetime, timezone
def at(t): return datetime.fromisoformat(t.replace("Z", "+00:00")).timestamp()
def iso(s): return datetime.fromtimestamp(s, timezone.utc).strftime("%m-%dT%H:%M:%S")
lo, hi = at(sys.argv[1]), at(sys.argv[2])
tokens, holds = collections.defaultdict(list), collections.defaultdict(list)
for f in ("holds.1.jsonl", "holds.jsonl"):
    with open(os.path.expanduser("~/.cache/l7r-build-slots/") + f, errors="replace") as fh:
        for line in fh:
            try: d = json.loads(line)
            except ValueError: continue
            if d.get("ev") == "Token": tokens[os.path.basename(d.get("clone", ""))].append((at(d["t0"]), d.get("pid"), d["token"]))
            elif d.get("ev") == "Hold": holds[d.get("pid")].append((at(d["t0"]), d["slot"]))
w = {}
for p in glob.glob("/diagram/.git/l7r-events/*.jsonl"):
    with open(p, errors="replace") as fh:
        for line in fh:
            if '"slot-wait"' not in line: continue
            try: d = json.loads(line)
            except ValueError: continue
            m = re.search(r"/\.worktrees/((b|light)\d+)$", d.get("clone", ""))
            if m and d.get("step") == "slot-wait" and not d.get("scratch") and lo <= at(d["t0"]) <= hi:
                t1 = at(d["t1"])
                near = min(tokens[m.group(1)], key=lambda x: abs(x[0] - t1), default=None)
                kind, token = "untold", "none"
                if near and abs(near[0] - t1) <= 3:
                    token = near[2]
                    slot = next((h[1] for h in sorted(holds[near[1]]) if h[0] >= near[0] - 3), "untold")
                    kind = slot if slot in ("small", "critical", "untold") else "long"
                w[(at(d["t0"]), t1, m.group(1), d.get("make") or "")] = (kind, token, d.get("task") or "?")
rows = sorted(w)
count = lambda xs: dict(collections.Counter(xs).most_common())
# The count of compiler places as each wait began, from the setting's own commits: a waiter's ticket names the count its run started
# with, and a ticket stands in line only with those of the same name (`slot/ticket.rs`, `slot/pool.rs`'s `kind`).
log = subprocess.run(["git", "-C", "/diagram", "log", "staging", "--format=%cI %s", "--since=2026-12-23T18:00:00Z", "--", "docs/settings/switches.json"], capture_output=True, text=True).stdout
counts = sorted((at(l.split()[0]), int(m.group(1))) for l in log.splitlines() if (m := re.search(r"compiler-places=(\d+)", l)))
def places(t): return next((n for a, n in reversed(counts) if a <= t), 8)
print("waits by the build they were for:", count(v[0] for v in w.values()))
def passers(i, same=False):
    return [j for j in rows if i[0] < j[0] and j[1] < i[1] and j[2] != i[2] and (not same or w[j][0] == w[i][0])]
for a in (170, 600, 1800):
    x = [i for i in rows if i[1] - i[0] >= a]
    print(f"{a} s or more: {len(x)} waits {count(w[i][0] for i in x)}; passed by {count(w[j][0] for i in x for j in passers(i))}")
    n = [len(passers(i, True)) for i in x if w[i][0] == "long"]
    if n: print(f"    long passed by long: median {statistics.median(n)}, most {max(n)}, sum {sum(n)}, in {sum(k > 0 for k in n)} of {len(n)}")
    why = collections.Counter()
    for i in x:
        for j in passers(i):
            why["short, by its token or slot" if w[j][1] == "token-quick" or w[j][0] == "small" else "critical, by its slot" if w[j][0] == "critical"
                else "begun under another count of places" if places(i[0]) != places(j[0]) else "the same count, no reason in the marks"] += 1
    print("    passes by reason:", dict(why.most_common()))
if len(sys.argv) > 3:
    for i in sorted(rows, key=lambda i: i[0] - i[1])[:int(sys.argv[3])]:
        print(f"{i[1] - i[0]:.0f} s from {iso(i[0])} {i[2]} {w[i][2]} {w[i][0]} {w[i][1]}, {places(i[0])} places:")
        for j in passers(i): print(f"    {j[2]} {w[j][2]} {w[j][0]} {w[j][1]} from {iso(j[0])} waited {j[1] - j[0]:.0f} s, {places(j[0])} places")
