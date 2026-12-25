# 519 T35: the two cuts of RN-251 replayed with 519 T23's model.py and replay.py, core read as a shared crate beside its three.
# usage, from a tree's root: python3 <this file> <tree> <git> <rev> <since>. On a tree with a cut built, its "today" is the after figure.
import os, sys
D = os.path.join(os.path.dirname(os.path.abspath(__file__)), "../../../../../records/measurements/2026-12-23/519-t23-shared-crate-cuts"); sys.path.insert(0, D)
import model
model.SHARED = ("l7r_base", "l7r_lane", "l7r_queue", "l7r_gate_core")
tree, git, rev, since = sys.argv[1:5]; sys.argv = ["", tree, git, since, rev]
exec(open(D + "/replay.py").read().split("if __name__")[0])
Q, C = "l7r_queue", "l7r_gate_core"
MOVED = ["builder_queue/idle", "handout", "handout/idle/stopped", "handout/idle/own_work"]
WALK = "Idle Verdict Walk Served fix_room held_at idle idle_past idle_past_in idle_walk_in runner_walk_in served".split()
KEEP = "owed owed_in names_id Pick own passes counted".split()
ITEMS = {Q: {**{"handout/" + x: Q for x in KEEP}, **{"builder_queue/" + x: "handout" for x in WALK}}}
CUTS = {
    "core: comment_form, ident_scope and test_files out": ({C: {"comments": ["comment_form", "ident_scope", "test_files"]}}, {}, (), "comments"),
    "queue: the idle handout out, above it": ({Q: {"handout": MOVED, Q: ["handout/idle"]}}, ITEMS, [(Q, "handout")], "handout"),
    "queue: the walk and the refusal alone, above it": ({Q: {"handout": MOVED[:2], Q: ["handout/idle"]}}, ITEMS, [(Q, "handout")], "handout"),
    "queue: the held-idle readings out, below it": ({Q: {"readings": ["handout/idle"]}}, {}, (), "readings"),
}
for code in (False, True):
    base = replay({}, code=code)
    print(f"today{', code alone' if code else ''}: {len(base[0])} commits, {sum(base[0])} crate builds, {sum(base[1])/1e6:.2f} M lines, {sum(base[2]):.0f} modeled s")
    for name, (cut, items, mend, new) in CUTS.items():
        if not all(any(p.startswith(x) for p in MODS[c]) for c, ps in cut.items() for x in next(iter(ps.values()))): print(f"  {name}: built"); continue
        _, up, size, why = build(cut, items, mend); r = replay(cut, items=items, mend=mend, code=code)
        print(f"  {name}: {size[new]} lines, {len(up({new})) - 1} crates above, {len({a for a, b in why if b == new})} of them naming it; saves "
              f"{sum(base[2]) - sum(r[2]):.0f} s ({100 * (1 - sum(r[2]) / sum(base[2])):.2f}%), {(sum(base[1]) - sum(r[1]))/1e6:.2f} M lines, {sum(base[0]) - sum(r[0])} builds")
up = build({})[1]; print("crates above:", {c: len(up({c})) - 1 for c in (C, Q, "l7r_gate_comments") if c in cr})
mv = {m + ".rs" for m in MOVED}; ed = [{p for c, p in ps if c == Q and not is_test(p)} for _, ps in LOG]; ed = [e for e in ed if e & mv]
print(f"commits editing a file of the handout's cut: {len(ed)}; {sum(e <= mv for e in ed)} of them edit no other library file of the queue")
