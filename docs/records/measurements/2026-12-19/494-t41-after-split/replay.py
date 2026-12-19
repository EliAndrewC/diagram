#!/usr/bin/env python3
"""494 T41: the guard crates a commit compiles, and their lines, before and after l7r_guard was split by family.
Each commit since <since> that touched a library file of l7r_guard is replayed: it compiles the families that now hold its modules,
each family built on one of them, and the leaf; before, the one crate, whole. Lines are the .rs lines of each crate as it stands, tests
counted. A module no family holds (the leaf's own, or one since deleted) counts as the leaf's and is listed.
usage: replay.py <repo root> <since> <rev>"""
import collections, os, re, subprocess, sys
ROOT, SINCE, REV = sys.argv[1:4]
G = os.path.join(ROOT, "rust/guard")
FAM = ["run_state", "session", "tree_rules"]
OLD = "rust/guard/src/"
home = {re.sub(r"\.rs$", "", f): fam for fam in FAM for f in os.listdir(f"{G}/{fam}/src/guards")}


def lines(d):
    return sum(
        sum(1 for _ in open(os.path.join(b, f), errors="replace"))
        for b, _, fs in os.walk(d) for f in fs if f.endswith(".rs")
    )


def deps(fam):
    s = open(f"{G}/{fam}/Cargo.toml").read()
    m = re.search(r"(?ms)^\[dependencies\]\n(.*?)(?=^\[|\Z)", s)
    return {x for x in FAM if m and re.search(rf"(?m)^l7r_guard_{x}\b", m.group(1))}


size = {f: lines(f"{G}/{f}/src") for f in FAM}
size["leaf"] = lines(f"{G}/src")
built_on = {f: {g for g in FAM if f in deps(g)} for f in FAM}
whole = sum(size.values())
print("lines", size, "whole", whole, "built on each", {k: sorted(v) for k, v in built_on.items()})
log = subprocess.run(
    ["git", "-C", ROOT, "log", "--no-merges", "--since", SINCE, "--format=@%h", "--name-only", REV, "--", OLD],
    capture_output=True, text=True, check=True).stdout
n = crates = moved = 0
hit, other = collections.Counter(), collections.Counter()
for blk in log.split("@")[1:]:
    touched = set()
    for path in blk.split("\n")[1:]:
        if not path.startswith(OLD) or not path.endswith(".rs"):
            continue
        q = path[len(OLD):-3].split("/")
        if "tests" in q:
            continue
        fam = home.get(q[1]) if q[0] == "guards" and len(q) > 1 else None
        if fam is None:
            other["/".join(q)] += 1
        touched.add(fam or "leaf")
    if not touched:
        continue
    hit.update(touched)
    built = touched | {"leaf"} | {g for f in touched if f in built_on for g in built_on[f]}
    n += 1
    crates += len(built)
    moved += sum(size[c] for c in built)
print(f"{n} commits touched a library file; commits touching each {dict(hit)}")
print(f"before: 1 crate, {whole} lines a commit; after: a mean of {crates / n:.2f} crates, {moved / n:.0f} lines ({100 * moved / n / whole:.0f}%)")
print("counted as the leaf's", dict(other))
