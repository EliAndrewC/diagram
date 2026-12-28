#!/usr/bin/env python3
# What the builds of finished small changes compiled, by why each unit was compiled (S2213).
#   python3 split.py <git dir> <from UTC> <to UTC> [most code lines, 10]
# A small change is a standalone or feature task whose commit on staging changes 1 to that many code lines of Rust: the larger of the
# lines added and taken out, tests, comments and blank lines apart. Its builds are the `build` lines of l7r-events/ under its id.
import collections, glob, json, re, subprocess, sys
git, since, until = sys.argv[1:4]
most = int(sys.argv[4]) if len(sys.argv) > 4 else 10
log = subprocess.run(["git", "--git-dir", git, "log", "staging", "develop", "--no-merges", "--since", since, "--until", until,
                      "--format=%x01%H %s", "-p", "-U0", "--", "rust"], capture_output=True, text=True, errors="replace").stdout
tasks = {}
for part in log.split("\x01")[1:]:
    head, _, diff = part.partition("\n")
    m = re.match(r"\S+ (?:standalone )?(?:(\d{3}) (T\d+)|(S\d+))\b", head)
    if not m:
        continue
    name = m[3] or m[1] + " " + m[2]
    row = tasks.setdefault(name, {"add": 0, "del": 0, "crates": set()})
    test = False
    for line in diff.split("\n"):
        if line.startswith("diff --git"):
            path = line.split(" b/")[-1]
            test = "test" in path or not path.endswith(".rs")
            c = re.match(r"rust/(.*?)/src/", path)
            if c:
                row["crates"].add("rust/" + c[1])
        elif line[:1] in "+-" and line[:3] not in ("+++", "---") and not test:
            body = line[1:].strip()
            if body and not body.startswith("//"):
                row["add" if line[0] == "+" else "del"] += 1
small = {k: v for k, v in tasks.items() if 1 <= max(v["add"], v["del"]) <= most}
names = {}
for d in subprocess.run(["git", "--git-dir", git, "grep", "-E", "^name = \"l7r", "develop", "--", "rust"], capture_output=True, text=True).stdout.split("\n"):
    m = re.match(r"develop:(.*)/Cargo.toml:name = \"(.*)\"", d)
    if m:
        names.setdefault(m[1], m[2].replace("-", "_"))
sums, count, wall, per, big = collections.Counter(), collections.Counter(), 0.0, collections.defaultdict(float), []
builds = 0
seen = set()
import datetime
ts = lambda x: datetime.datetime.fromisoformat(x.replace("Z", "+00:00")).timestamp()
firsts = set()
for path in glob.glob(git + "/l7r-events/*.jsonl"):
    for line in open(path, errors="replace"):
        if '"units"' not in line or '"step":"build"' not in line:
            continue
        try:
            e = json.loads(line)
        except ValueError:
            continue
        task = e.get("task", "")
        name = task if re.match(r"S\d+$", task) else (path.split("/")[-1][:3] + " " + task)
        if name not in small or "/.worktrees/b" not in (e.get("clone") or "") or line in seen:
            continue
        seen.add(line)
        own = {names.get(c, c) for c in small[name]["crates"]}
        w = ts(e["t1"]) - ts(e["t0"])
        builds += 1
        wall += w
        per[name] += w
        for u in e["units"]:
            crate = u["crate"].replace("-", "_")
            what = "own" if crate in own else "above/other" if crate.startswith("l7r") else "outside"
            kind = "test" if u["kind"].startswith("test") else "bin" if u["kind"].startswith("bin") else "lib"
            again = (name, crate, kind) in firsts
            firsts.add((name, crate, kind))
            key = (what, kind, "served" if u.get("served") else "again" if again else "first")
            u.setdefault("secs", 0.0)
            sums[key] += u["secs"]
            count[key] += 1
            big.append((u["secs"], name, u["crate"], u["kind"], key, u.get("why")))
print(f"{len(small)} small changes on staging or develop, {len(per)} with builds; {builds} builds, {wall / 60:.1f} min wall; units {sum(sums.values()) / 60:.1f} min")
for k, v in sums.most_common():
    print(f"{v / 60:7.1f} min {100 * v / sum(sums.values()):5.1f}% {count[k]:5d} units  {v / count[k]:6.1f} s each  {' '.join(k)}")
print("a change, wall s:", " ".join(f"{k}={v:.0f}" for k, v in sorted(per.items(), key=lambda x: -x[1])))
for b in sorted(big, reverse=True)[:25]:
    print(b)
