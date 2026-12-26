# 519 T34: 519 T23's replay (`../../2026-12-23/519-t23-shared-crate-cuts/replay.py`) over the two pieces moved out of `l7r_base`.
# usage: replay34.py <the tree before the move> <the tree after it> <git> <since> <rev>
import os, sys
HERE = os.path.dirname(os.path.abspath(__file__)); sys.path.insert(0, os.path.join(HERE, "../../2026-12-23/519-t23-shared-crate-cuts"))
old, new, git, since, rev = sys.argv[1:6]
sys.argv = ["replay.py", old, git, since, rev]
from replay import *
RULES, MEM = "l7r_guard_tree_rules", "l7r_gate_memory"
APART = dict(piece={RULES: ["tool/apart"]}, items={"tool/ask_gate_apart": RULES}, mend=(("l7r_base", RULES),))
CONSTS = {"mem_limit/" + x: "l7r_lane" for x in "TOKENS START_ROOM_MIB START_STALL_PCT".split()}
MEMORY = dict(piece={MEM: ["mem_limit", "memuse"]}, items=CONSTS, mend=())
print(f"since {since} at {rev}: {len(LOG)} commits to rust/, {len(CODE)} that change code")
# the base cut into nothing: its users are then read from the names, as a cut's are, and not from the manifests, whose lines for tests'
# sake or for a re-export would count as a saving of any cut
r0 = replay({"l7r_base": {}})
def say(name, *moves):
    piece, items, mend = {}, {}, ()
    for m in moves: piece.update(m["piece"]); items.update(m["items"]); mend += m["mend"]
    cut, items = {"l7r_base": piece}, {"l7r_base": items}
    up, size = build(cut, items, mend)[1:3]; r = replay(cut, items=items, mend=mend)
    print(f"{name}: above " + ", ".join(f"{p} {len(up({p})) - 1}" for p in piece) + f"; saved {sum(r0[0]) - sum(r[0])} crate builds, "
          f"{(sum(r0[1]) - sum(r[1])) / 1e6:.2f} M lines, {sum(r0[2]) - sum(r[2]):.0f} modeled s of {sum(r0[2]):.0f}; {sum(b < a for a, b in zip(r0[1], r[1]))} commits lighter")
say("tool/apart into tree_rules", APART)
say("mem_limit and memuse a crate, their settings' defaults left behind (names made public alone)", {**MEMORY, "items": {}})
say("mem_limit and memuse a crate, the defaults to l7r_lane", MEMORY)
say("both", APART, MEMORY)
for label, tree in ("before", old), ("after", new):
    crates = load(tree); above = collections.defaultdict(set)
    for c, v in crates.items():
        for d in v["deps"]: above[d].add(c)
    def over(c):
        s, st = set(), [c]
        while st:
            for y in above[st.pop()] - s: s.add(y); st.append(y)
        return len(s)
    print(f"{label}, as the manifests stand: " + ", ".join(f"{c} {over(c)} above" for c in ("l7r_base", "l7r_lane", MEM, RULES) if c in crates))
