"""Who passed the long waits: spread.py's waits (the same lines, the same bands), each told by the build it was for.

    python3 passers.py <from UTC> <to UTC>

A wait ends as its run takes its first compiler token: the `Token` line of its tree nearest the wait's end, 3 s either side, names the
token and the process. That process's next `Hold` line names the slot its build then ran in: `small` the short lane, `critical` the critical slot, `wide`,
`room` and `overflow` any other. The marks go back to 2026-12-22T13:16Z. Since S1860 a wait's own line
says which line the build stood in (`l7r_gate_rustc_base::line`): where both waits say it, a pass is told by that alone, and only a pass
"IN THE SAME LINE", the long wait never out of the line for its directory, is one that the order should not allow.
There the order is that of the times they joined it (`line_since`), since a tool build's span starts at its earlier wait for a build slot.
`case.py` beside this holds made-up waits whose reasons are known.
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
for p in glob.glob(os.environ.get("PASSERS_EVENTS", "/diagram/.git/l7r-events") + "/*.jsonl"):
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
                w[(at(d["t0"]), t1, m.group(1), d.get("make") or "")] = (kind, token, d.get("task") or "?", d)
rows = sorted(w)
count = lambda xs: dict(collections.Counter(xs).most_common())
# The count of compiler places as each wait began, from the setting's own commits: a waiter's ticket names the count its run started
# with, and a ticket stands in line only with those of the same name (`slot/ticket.rs`, `slot/pool.rs`'s `kind`).
log = subprocess.run(["git", "-C", "/diagram", "log", "staging", "--format=%cI %s", "--since=2026-12-23T18:00:00Z", "--", "docs/settings/switches.json"], capture_output=True, text=True).stdout
counts = sorted((at(l.split()[0]), int(m.group(1))) for l in log.splitlines() if (m := re.search(r"compiler-places=(\d+)", l)))
def places(t): return next((n for a, n in reversed(counts) if a <= t), 8)
print("waits by the build they were for:", count(v[0] for v in w.values()))
def passers(i, same=False):
    # by the times they joined their lines where both say it, else by the waits' starts
    def later(j):
        a, b = w[i][3].get("line_since"), w[j][3].get("line_since")
        return a < b if a and b else i[0] < j[0]
    return [j for j in rows if later(j) and j[1] < i[1] and j[2] != i[2] and (not same or w[j][0] == w[i][0])]
# The reason of `j`'s pass over `i` by the lines both waits name; none where either names none.
def by_line(i, j):
    a, b = w[i][3], w[j][3]
    if a.get("left_line"): return "the long wait left the line for its directory"
    if "ticket" not in a or "ticket" not in b: return None
    if a["line"] != b["line"]: return "another line: " + b["line"]
    ends = lambda d: d.get("ticket_end", d["ticket"])
    return "IN THE SAME LINE" if ends(a) == ends(b) else "the same kind of line under other settings"
for a in (170, 600, 1800):
    x = [i for i in rows if i[1] - i[0] >= a]
    print(f"{a} s or more: {len(x)} waits {count(w[i][0] for i in x)}; passed by {count(w[j][0] for i in x for j in passers(i))}")
    n = [len(passers(i, True)) for i in x if w[i][0] == "long"]
    if n: print(f"    long passed by long: median {statistics.median(n)}, most {max(n)}, sum {sum(n)}, in {sum(k > 0 for k in n)} of {len(n)}")
    why = collections.Counter()
    for i in x:
        for j in passers(i):
            why[by_line(i, j) or ("short, by its token or slot" if w[j][1] == "token-quick" or w[j][0] == "small" else "critical, by its slot" if w[j][0] == "critical"
                else "begun under another count of places" if places(i[0]) != places(j[0]) else "the same count, no reason in the marks")] += 1
    print("    passes by reason:", dict(why.most_common()))
if len(sys.argv) > 3:
    for i in sorted(rows, key=lambda i: i[0] - i[1])[:int(sys.argv[3])]:
        print(f"{i[1] - i[0]:.0f} s from {iso(i[0])} {i[2]} {w[i][2]} {w[i][0]} {w[i][1]}, {places(i[0])} places:")
        for j in passers(i): print(f"    {j[2]} {w[j][2]} {w[j][0]} {w[j][1]} from {iso(j[0])} waited {j[1] - j[0]:.0f} s, {places(j[0])} places")
