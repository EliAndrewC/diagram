#!/usr/bin/env python3
# Which crates' test programs cost the builders of small changes most compile minutes (S2237).
#   python3 by_crate.py <git dir> <from UTC> <to UTC> [most code lines, 10]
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
import datetime
ts = lambda x: datetime.datetime.fromisoformat(x.replace("Z", "+00:00")).timestamp()
rows, seen = collections.defaultdict(lambda: [0, 0.0, set(), []]), set()
total = collections.Counter()
for path in glob.glob(git + "/l7r-events/*.jsonl"):
    for line in open(path, errors="replace"):
        if '"units"' not in line or '"step":"build"' not in line or line in seen:
            continue
        try:
            e = json.loads(line)
        except ValueError:
            continue
        task = e.get("task", "")
        name = task if re.match(r"S\d+$", task) else (path.split("/")[-1][:3] + " " + task)
        if name not in small or "/.worktrees/b" not in (e.get("clone") or ""):
            continue
        seen.add(line)
        own = {names.get(c, c) for c in small[name]["crates"]}
        for u in e["units"]:
            if u.get("served"):
                continue
            crate, secs = u["crate"].replace("-", "_"), u.get("secs") or 0.0
            test = u["kind"].startswith("test")
            total["test program" if test else "library"] += secs
            if test:
                total["of them, a changed crate's"] += secs if crate in own else 0
                r = rows[crate, "changed" if crate in own else "not changed"]
                r[0] += 1
                r[1] += secs
                r[2].add(name)
                r[3].append(secs)
print(f"{len(small)} small changes, builds of {len({l for r in rows.values() for l in r[2]})}; minutes:", {k: round(v / 60, 1) for k, v in total.items()})
print("minutes  compiles  tasks  median s  crate")
for (crate, what), (n, secs, by, each) in sorted(rows.items(), key=lambda x: -x[1][1])[:25]:
    print(f"{secs / 60:7.1f} {n:9d} {len(by):6d} {sorted(each)[n // 2]:9.1f}  {crate} ({what})")
