#!/usr/bin/env python3
"""494 T40: the crates a commit compiles, before and after l7r_shared was split: 494 T16's replay (split.py) over the manifests as built.
Each commit of T16's window that touched a library file of l7r_shared compiles the pieces that now hold its modules and every
crate that depends on one, through any path; before, l7r_shared and all that depended on it. The map crates are left out, as there.
usage: replay.py <repo root> <since> <rev>"""
import collections, glob, os, re, subprocess, sys
ROOT, SINCE, REV = sys.argv[1:4]
MAP = {"l7r_mode_a", "l7r_phases"}
B = os.path.join(ROOT, "rust/guard/shared")
PIECES = [p for p in ("base", "records", "hooks", "lane", "queue")]
home = {}
for p in PIECES:
    for pre, d in (("", "src"), ("guards/", "src/guards")):
        d = os.path.join(B, p, d)
        for f in os.listdir(d) if os.path.isdir(d) else ():
            if f.endswith(".rs") and f not in ("lib.rs", "tests.rs"): home[pre + f[:-3]] = "l7r_" + p
home["suite_tools"] = "l7r_base"; home["builder_queue/task_refs"] = "l7r_lane"; home["lane_log/kept"] = "l7r_base"; home["pool_hold/soft_cap"] = home.get("soft_cap", "l7r_base")  # 494 T39's moves
deps = {}
for f in glob.glob(os.path.join(ROOT, "rust", "**", "Cargo.toml"), recursive=True):
    s = open(f).read(); n = re.search(r'(?m)^name = "([^"]+)"', s)
    if not n or "/target/" in f or n.group(1) in MAP: continue
    d = re.search(r"(?ms)^\[dependencies\]\n(.*?)(?=^\[|\Z)", s)
    deps[n.group(1)] = set(re.findall(r"(?m)^(l7r_\w+)", d.group(1))) if d else set()
rev = collections.defaultdict(set)
for c, ds in deps.items():
    for d in ds: rev[d].add(c)
def closure(start):
    seen, todo = set(), [start]
    while todo:
        for y in rev[todo.pop()]:
            if y not in seen: seen.add(y); todo.append(y)
    return seen
for p in PIECES: print(f"l7r_{p}: direct dependents {len(rev['l7r_' + p])}, rebuilt with it {len(closure('l7r_' + p))}")
log = subprocess.run(["git", "-C", ROOT, "log", "--no-merges", "--since", SINCE, "--format=@%h", "--name-only", REV, "--", "rust/guard/shared/src"], capture_output=True, text=True, check=True).stdout
tot = n = 0; hit = collections.Counter(); lost = collections.Counter()
for blk in log.split("@")[1:]:
    ps = set()
    for l in blk.split("\n")[1:]:
        r = l.removeprefix("rust/guard/shared/src/")
        if r == l or not r.endswith(".rs"): continue
        q = r[:-3].split("/")
        if "tests" in q or r == "lib.rs": continue
        k = next((home["/".join(q[:i])] for i in (2, 1) if "/".join(q[:i]) in home), None)
        if k is None: lost[r] += 1
        else: ps.add(k)
    if not ps: continue
    r = set(ps)
    for p in ps: r |= closure(p); hit[p] += 1
    tot += len(r); n += 1
every = {c for c in deps if c not in {"l7r_" + p for p in PIECES}}
below = set().union(*(closure("l7r_" + p) for p in PIECES)) & every
print(f"{n} commits to its library files: before {1 + len(below)} crates compiled a commit, after a mean of {tot / n:.1f}; commits touching each piece {dict(hit)}; files no module holds now {dict(lost)}")
