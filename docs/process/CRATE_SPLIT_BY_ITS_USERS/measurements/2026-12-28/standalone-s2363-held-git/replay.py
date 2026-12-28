#!/usr/bin/env python3
# What an edit of the tests' git in memory (l7r_held_git) costs the builders in crates compiled only because it stands under them, and
# what would be spared were it named by test programs alone (S2363). Reads the logged builds; compiles and writes nothing.
#   python3 replay.py <tree> <git dir> <from UTC> <to UTC>
# A unit counts as spared where it is a library (a test program is taken to name the crate still, so this is a bound from below for the
# programs that would not), was compiled for a crate under it, and no crate under it but l7r_held_git was changed by a file of its own.
import collections, glob, json, os, re, subprocess, sys
tree, git, since, until = sys.argv[1:5]
HELD = "l7r_held_git"
deps = {}
for f in subprocess.run(["git", "-C", tree, "ls-files", "rust"], capture_output=True, text=True).stdout.split():
    if not f.endswith("Cargo.toml"):
        continue
    body = "\n".join(l for l in open(os.path.join(tree, f)).read().split("\n") if not l.lstrip().startswith("#"))
    m = re.search(r'^name = "(l7r[\w-]*)"', body, re.M)
    if m:
        parts = body.split("[dev-dependencies]")
        find = lambda t: {x.replace("-", "_") for x in re.findall(r"^(l7r[\w-]*)\s*=", t, re.M)}
        deps[m[1].replace("-", "_")] = (find(parts[0]), find(parts[1]) if len(parts) > 1 else set())
def under(crate, test):
    lib, dev = deps.get(crate, (set(), set()))
    got, todo = set(), list(lib | (dev if test else set()))
    while todo:
        x = todo.pop()
        if x not in got:
            got.add(x)
            todo += deps.get(x, (set(), set()))[0]
    return got
days = collections.defaultdict(collections.Counter)
tasks, whys, seen = collections.Counter(), collections.Counter(), set()
for path in glob.glob(git + "/l7r-events/*.jsonl"):
    for line in open(path, errors="replace"):
        if '"units"' not in line or '"step":"build"' not in line or line in seen:
            continue
        try:
            e = json.loads(line)
        except ValueError:
            continue
        if not since <= e.get("t0", "") < until or "/.worktrees/b" not in (e.get("clone") or ""):
            continue
        seen.add(line)
        day = days[e["t0"][:10]]
        units = [u for u in e["units"] if not u.get("served")]
        if not units:
            continue
        day["builds"] += 1
        own = {u["crate"].replace("-", "_") for u in units if not u.get("why", "").startswith("dep ")}
        for u in units:
            crate, secs, test = u["crate"].replace("-", "_"), u.get("secs") or 0.0, u["kind"].startswith("test")
            day["s all"] += secs
            whys[u.get("why", "none").split(" ")[0]] += 1
        if HELD not in own:
            continue
        day["builds after its edit"] += 1
        for u in units:
            crate, secs, test = u["crate"].replace("-", "_"), u.get("secs") or 0.0, u["kind"].startswith("test")
            if not u.get("why", "").startswith("dep ") or HELD not in under(crate, test) or under(crate, test) & own - {HELD}:
                continue
            day["s its test programs" if test else "s spared libraries"] += secs
            tasks[e.get("task", "")] += 0 if test else secs
print("why a unit was compiled:", dict(whys.most_common(8)))
total = collections.Counter()
for d in sorted(days):
    total += days[d]
for d, c in [*sorted(days.items()), ("all", total)]:
    share = 100 * c["s spared libraries"] / max(c["s all"], 1)
    print(d, " ".join(f"{k[2:]} {v / 60:.1f} min;" if k.startswith("s ") else f"{k} {v};" for k, v in sorted(c.items())), f"spared {share:.2f}%")
print("spared, by task, min:", {k: round(v / 60, 1) for k, v in tasks.most_common(10)})
