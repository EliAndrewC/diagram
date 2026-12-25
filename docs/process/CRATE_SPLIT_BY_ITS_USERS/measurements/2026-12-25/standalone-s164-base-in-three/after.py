# S164: l7r_base in three as it was built, replayed over the builders' own builds against the tree before the cut. S157's replay
# (../standalone-s157-eight-crates) is asked for each tree as it stands, with no candidate cut laid over either.
# usage: python3 after.py <tree before> <tree after> <git dir> <phase.jsonl> 2026-12-22
import os, sys, subprocess, collections
sys.dont_write_bytecode = True
sys.path.insert(0, os.path.join(os.path.dirname(os.path.abspath(__file__)), "..", "standalone-s157-eight-crates"))
import replay as R
sys.setrecursionlimit(9999)
NEW = ["l7r_text", "l7r_os"]

def above(dep, c):
    rev = collections.defaultdict(set)
    for x, d in dep.items():
        for y in d: rev[y].add(x)
    seen, st = {c}, [c]
    while st:
        for y in rev[st.pop()]:
            if y not in seen: seen.add(y); st.append(y)
    return seen - {c}, rev

def commits(w, tree, name):
    out = subprocess.run(["git", "-C", tree, "log", "--no-merges", "--since", "2026-12-20", "--format=@%h", "--name-only", sys.argv[6] if len(sys.argv) > 6 else "HEAD", "--", "rust"], capture_output=True, text=True).stdout
    sets = [{x for x in map(w.home, b.split()[1:]) if x and not R.is_test(x[1])} for b in out.split("@")[1:]]
    _, dep, _, size, _ = R.graph(w, {}); s = n = 0
    ups = {}
    for fs in sets:
        hit = set()
        for c in {c for c, _ in fs}:
            if c not in ups: ups[c] = above(dep, c)[0] | {c}
            hit |= ups[c]
        n += len(hit); s += sum(R.sec(c, size[c]) for c in hit)
    print(f"{name}: {len(sets)} commits since 2026-12-20, {s:.0f} modeled s, {n} crate builds", flush=True)

def main():
    before, after, git, log, since = sys.argv[1:6]
    a = R.World(before, git, log, since); ra = R.replay(a, {}); commits(a, after, "before")
    print("before: crates above l7r_base", len(above(R.graph(a, {})[1], "l7r_base")[0]), flush=True)
    R.EIGHT.extend(NEW)
    b = R.World(after, git, log, since)
    for x in b.B:                                # a check of the old crate names the pieces the work edits
        if "l7r_base" in x["roots"]:
            e = {c for c, f in x["own"] if c in ["l7r_base", *NEW]}
            x["roots"] = x["roots"] - {"l7r_base"} | (e or {"l7r_base"})
    assert [(x["tree"], x["a"]) for x in a.B] == [(x["tree"], x["a"]) for x in b.B]
    rb = R.replay(b, {}); commits(b, after, "after")
    dep = R.graph(b, {})[1]
    for c in ["l7r_base", *NEW]: print(f"after: crates above {c}", len(above(dep, c)[0]), "- library lines", sum(n for (k, _), n in b.lib.items() if k == c))
    tot = sum(x["min"] for x in b.B); v, day = R.saved(a, ra, rb)
    print(f"{len(b.B)} builds, {tot:.0f} min; spared {v:.0f} min ({100 * v / tot:.2f}%), crate builds {sum(x[1] for x in rb) - sum(x[1] for x in ra):+d}, by day", {k: round(z) for k, z in sorted(day.items())})

if __name__ == "__main__": main()
