#!/usr/bin/env python3
# Candidate cuts of l7r_guard_run_state by its users, replayed; nothing is compiled and nothing is written (S2264).
#   python3 replay.py <tree, the crate whole> <git dir> <from UTC> <to UTC>
# 1. The builders' logged compiles of its test program, each charged by the lines of the pieces its task edited (S2237's model: FIXED
#    seconds a compile, the rest by lines, LIB seconds each 1,000 lines of the lower piece's library under the upper piece's tests).
# 2. Every commit to rust/ in the window that edits the crate's library: the crates above it built again, before and after.
import collections, os, re, sys
here, args = os.path.dirname(os.path.abspath(__file__)), sys.argv[1:5]
sys.argv = ["cuts.py", *args, "10", "0"]
src = open(os.path.join(here, "../../2026-12-27/standalone-s2237-test-programs/cuts.py")).read()
exec(src.split("def graph")[0])
CRATE, AT = "l7r_guard_run_state", "rust/guard/run_state/src/guards/"
ALL = "pair engine_freeze phase_source new_file blocked_fetch agent_stall"
UPPER = {
    "all that l7r_guard alone uses": ALL,
    "the same but agent_stall": ALL.replace(" agent_stall", ""),
    "the same but agent_stall and blocked_fetch": ALL.replace(" blocked_fetch agent_stall", ""),
    "pair alone": "pair",
}
def count(paths):
    return sum(open(os.path.join(tree, p)).read().count("\n") for p in paths)
files = [f for f in sh("git", "-C", tree, "ls-files", "rust/guard/run_state/src").split() if f.endswith(".rs")]
is_test = lambda f: "test" in f.split("/src/")[-1]
guard = lambda f: re.sub(r"_hooks.*", "", f[len(AT):]) if f.startswith(AT) else ""
total = count(files)
# the crates above, by the manifests
dep = {}
for c, d in dirs.items():
    body = open(os.path.join(tree, d, "Cargo.toml")).read().split("[dev-dependencies]")[0]
    dep[c] = {m.replace("-", "_") for m in re.findall(r"^(l7r[\w-]*)\s*=", body, re.M)} & set(dirs)
def above(c):
    got, todo = set(), [c]
    while todo:
        x = todo.pop()
        for y in dep:
            if x in dep[y] and y not in got:
                got.add(y); todo.append(y)
    return got
up_all, up_top = above(CRATE), above("l7r_guard") | {"l7r_guard"}
libs = {c: count([f for f in sh("git", "-C", tree, "ls-files", dirs[c] + "/src").split() if f.endswith(".rs") and not is_test(f)]) for c in up_all}
runs = []
for (c, t), s in spent.items():
    ed = {guard(f) for f in tasks.get(t, {"files": ()})["files"] if f.startswith("rust/guard/run_state/src/")}
    if c == CRATE and ed:
        runs.append((ed, s, 1 <= max(tasks[t]["n"]) <= most, t))
def pieces(name):
    ups = set(UPPER[name].split())
    hi = count([f for f in files if guard(f) in ups])
    return ups, hi, total - hi, count([f for f in files if guard(f) not in ups and not is_test(f)])
def after(s, u, l, hi, lo, lolib):
    return sum(FIXED * (u + l) + max(x - FIXED, 0) / total * (hi * u + lo * l) + (lolib * LIB / 1000 if u else 0) for x in s) / 60
def main():
    was, small = sum(sum(r[1]) for r in runs) / 60, sum(sum(r[1]) for r in runs if r[2]) / 60
    print(f"{since} to {until}: {len(runs)} tasks, {sum(len(r[1]) for r in runs)} compiles of its test program, {was:.1f} min ({small:.1f} in small changes) of builders' {allmin:.0f}")
    owner = {d + "/src/": c for c, d in dirs.items()}
    home = lambda p: owner.get(p[:p.index("/src/") + 5])
    commits = []
    for part in sh("git", "--git-dir", git, "log", "staging", "develop", "--no-merges", "--since", since, "--until", until, "--format=%x01%h", "--name-only", "--", "rust").split("\x01")[1:]:
        ps = [p for p in part.split()[1:] if p.endswith(".rs") and "/src/" in p and not is_test(p)]
        if any(p.startswith("rust/guard/run_state/src/") for p in ps):
            commits.append(ps)
    for name in UPPER:
        ups, hi, lo, lolib = pieces(name)
        now, kinds = [0.0, 0.0], collections.Counter()
        for ed, s, k, _ in runs:
            u, l = bool(ed & ups), bool(ed - ups)
            kinds["both" if u and l else "upper" if u else "lower"] += len(s)
            now[0] += after(s, u, l, hi, lo, lolib); now[1] += after(s, u, l, hi, lo, lolib) if k else 0
        # the crates between, left alone by a commit that edits the upper piece and nothing else under them
        saved = alone = 0
        for ps in commits:
            hit = {home(p) for p in ps} - {None}
            if {guard(p) for p in ps if home(p) == CRATE} <= ups:
                alone += 1
                saved += len(up_all - up_top - set().union(*[above(c) | {c} for c in hit - {CRATE}]))
        print(f"  {name}: upper {hi} lines, lower {lo}; compiles {dict(kinds)}; now {now[0]:.1f} min, spared {was - now[0]:.1f} ({100 * (was - now[0]) / allmin:.2f}%), small {small - now[1]:.1f}; "
              f"{alone} of {len(commits)} commits to its library edit the upper alone, sparing {saved} builds of the crates above")
if __name__ == "__main__":
    main()
