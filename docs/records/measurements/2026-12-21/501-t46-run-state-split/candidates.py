# 501 T46: the cuts of l7r_guard_run_state weighed - a week of its commits charged each cut's crates and what is built on them (lib edits)
# usage: candidates.py <tree> <git repo> <since> <rev>
import collections, os, re, subprocess, sys
tree, git, since, rev = sys.argv[1:5]
F = os.path.join(tree, "rust", "guard")
P = "rust/guard/run_state/src/guards/"
is_test = lambda p: bool(re.search(r"(^|/)tests?(/|\.rs$)|_tests?(/|\.rs$)", p))
def count(d):
    return sum(open(os.path.join(b, f)).read().count("\n") for b, _, fs in os.walk(d) for f in fs if f.endswith(".rs"))
g = collections.Counter()
for b, _, fs in os.walk(os.path.join(tree, P)):
    for f in fs:
        if f.endswith(".rs"):
            p = os.path.join(b, f)
            g[os.path.relpath(p, os.path.join(tree, P)).split("/")[0].removesuffix(".rs")] += open(p).read().count("\n")
session, leaf = count(F + "/session/src"), count(F + "/src")
out = subprocess.run(["git", "-C", git, "log", "--no-merges", "--since", since, "--format=@%h", "--name-only", rev, "--", P],
                     capture_output=True, text=True, check=True).stdout
commits = [[x[len(P):] for x in b.split("\n") if x.startswith(P) and x.endswith(".rs")] for b in out.split("@")[1:]]
commits = [c for c in commits if c]
UP = {"scratch_sweep_hooks", "clone_sync_hooks", "idle_tests_hooks"}
CMD = {"make_only_hooks", "guard_file_hooks", "readme_hooks", "context_cap_hooks", "static_runs_hooks", "no_poll_hooks", "shell_check_hooks", "gate_hooks"}
cuts = {
    "as it stands": ({}, {"rest": {"session"}}),
    "sweeps out alone": ({u: "sweeps" for u in UP}, {"rest": {"session"}}),
    "three, run_state over commands (gate_write, measure as named)": (
        {**{u: "sweeps" for u in UP}, **{c: "commands" for c in CMD | {"measure_hooks"}}}, {"commands": {"rest", "session"}, "rest": {"session"}}),
    "three, commands over run_state, session on both": (
        {**{u: "sweeps" for u in UP}, **{c: "commands" for c in CMD | {"gate_write_hooks"}}}, {"rest": {"commands", "session"}, "commands": {"session"}}),
    "three, commands over run_state, session on run_state alone": (
        {**{u: "sweeps" for u in UP}, **{c: "commands" for c in CMD | {"gate_write_hooks"}}}, {"rest": {"commands", "session"}}),
}
print(f"{len(commits)} commits since {since} at {rev}; session {session/1000:.1f}k, leaf {leaf/1000:.1f}k")
for name, (where, up) in cuts.items():
    size = collections.Counter({"session": session, "leaf": leaf})
    for m, n in g.items():
        size[where.get(m, "rest")] += n
    own = tot = 0
    for ps in commits:
        of = lambda p: where.get(p.split("/")[0].removesuffix(".rs"), "rest")
        hit = {of(p) for p in ps}
        lib = {of(p) for p in ps if not is_test(p)}
        allc = set(hit)
        if lib:
            allc |= {"leaf"} | set().union(*(up.get(x, set()) for x in lib))
        own += sum(size[x] for x in hit)
        tot += sum(size[x] for x in allc)
    print(f"{name}: {dict((k, v) for k, v in size.items() if k not in ('session', 'leaf'))} own {own/len(commits)/1000:.1f}k with dependents {tot/len(commits)/1000:.1f}k")
