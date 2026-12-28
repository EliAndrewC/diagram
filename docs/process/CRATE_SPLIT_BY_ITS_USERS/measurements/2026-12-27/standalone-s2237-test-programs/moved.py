#!/usr/bin/env python3
# The built cut replayed on the moved tree (S2237): each compile of the old `lane` test program after an edit of it, charged by the lines
# of the crates that edit makes stale now. python3 moved.py <tree with the cut> <git dir> <from UTC> <to UTC>
import collections, os, sys
here, args = os.path.dirname(os.path.abspath(__file__)), sys.argv[1:5]
sys.argv = ["cuts.py", *args, "10", "0"]
exec(open(os.path.join(here, "cuts.py")).read().split("def graph")[0])
def lines(crate, tests):
    n = 0
    for f in sh("git", "-C", tree, "ls-files", "-co", "--exclude-standard", f"rust/gate/crates/{crate}/src").split():
        p = os.path.join(tree, f)
        if f.endswith(".rs") and os.path.exists(p) and (tests or "test" not in f):
            n += open(p).read().count("\n")
    return n
lane, flow, lib = lines("lane", True), lines("lane_flow", True), lines("lane", False)
was = collections.Counter(); now = collections.Counter(); runs = collections.Counter()
for (c, t), s in spent.items():
    files = {f for f in tasks.get(t, {"files": ()})["files"] if f.startswith("rust/gate/crates/lane/src/") or f.startswith("rust/gate/crates/lane_flow/src/")}
    if c != "l7r_gate_lane" or not files:
        continue
    f, o = any("/src/flow" in x for x in files), any("/src/flow" not in x for x in files)
    kind = "flow cases alone" if not o else "both" if f else "the lane's own files alone"
    for x in s:
        body = max(x - FIXED, 0) / (lane + flow)
        was[kind] += x / 60
        now[kind] += (FIXED * (f + o) + body * ((flow if f else 0) + (lane if o else 0)) + (lib * LIB / 1000 if f and o else 0)) / 60
        runs[kind] += 1
print(f"lines: lane {lane} (its library {lib}), lane_flow {flow}")
for k in was:
    print(f"{k}: {runs[k]} compiles, {was[k]:.1f} min, now {now[k]:.1f}")
print(f"in all {sum(was.values()):.1f} min, now {sum(now.values()):.1f}: {sum(was.values()) - sum(now.values()):.1f} spared, {100 * (sum(was.values()) - sum(now.values())) / allmin:.2f}% of builders' {allmin:.0f} compile minutes")
