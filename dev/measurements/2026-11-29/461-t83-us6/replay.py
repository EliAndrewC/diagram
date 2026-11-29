#!/usr/bin/env python3
"""461 T83 (US6, FR-011, SC-007): replay the builders' handouts under the scheduling policy.

For each `brief` row of the pool's log in a window, a WORLD is rebuilt as it stood just before the row - the clone's checkout as
origin/main's first-parent commit at that second, the pool's registry from the log's take/release rows, the pool, lane, repairs,
task-start and set-down logs cut at that second, a done ref for each task handed in and not yet ticked - in a scratch git repository,
and today's `l7r-gate builder-next` (the one reader, `builder_queue::policy::ranked`) is asked there. Nothing is written to the clone.

    python3 -I replay.py world <utc> <out-dir> [--policy-add LINE]     build one world (a check by hand)
    python3 -I replay.py run <since> <until> <out.jsonl> [--policy-add LINE] [--policy-file PATH]

`--policy-add` appends a line to the record as the world's commit held it (part 1: `461 all`, SC-007's hypothetical);
`--policy-file` replaces it (where the world's commit holds no record, today's is used).
Each output row: the brief row, the world's commit, the pick and every ranked line builder-next printed.
"""
import json
import os
import re
import shutil
import subprocess
import sys

CLONE = "/diagram/.clones/diagram-backlog"
COMMON = CLONE + "/.git"
BIN = os.path.expanduser("~/.cache/l7r-cargo-target/diagram-backlog-t269/tool/l7r-gate")
TODAY_POLICY = "/diagram/.clones/diagram-backlog-t269/dev/builder-policy.txt"
KEEP = re.compile(r"^(specs/[^/]+/(tasks|tasks-done|plan|spec)\.md|specs/[^/]+/(queue\.txt|arbiter\.jsonl)|Makefile|"
                  r"dev/builder-policy\.txt|rust/parked/src/.*)$")
RESERVED = ("-land", "-check")


def rows(path):
    out = []
    try:
        with open(path) as f:
            for line in f:
                try:
                    out.append(json.loads(line))
                except ValueError:
                    pass
    except FileNotFoundError:
        pass
    return out


def cut(path, utc):
    """The log's lines whose utc is before `utc`, as written (a row with no utc is kept)."""
    keep = []
    try:
        with open(path) as f:
            for line in f:
                try:
                    r = json.loads(line)
                except ValueError:
                    continue
                if str(r.get("utc", "")) < utc:
                    keep.append(line if line.endswith("\n") else line + "\n")
    except FileNotFoundError:
        pass
    return keep


def tasks_of(detail):
    """`461 T22` / `461 T32,T33` / `464 464:T51,461:T91` -> [(key, task)]."""
    key, _, ids = detail.partition(" ")
    out = []
    for t in re.split(r"[ ,]+", ids):
        if not t:
            continue
        if ":" in t:
            k, t = t.split(":", 1)
            out.append((k, t))
        elif re.fullmatch(r"T\d+", t):
            out.append((key, t))
    return out


def registry(pool, utc):
    trees = {}
    for r in pool:
        if r.get("utc", "") >= utc:
            break
        t = r.get("tree", "")
        if t.endswith(RESERVED) or not t:
            continue
        if r["event"] in ("adopt", "release"):
            trees[t] = {"tree": t, "feature": "", "tasks": [], "since": r["utc"]}
        elif r["event"] == "take":
            ts = tasks_of(r["detail"])
            if r["detail"] == "free" or not ts:
                trees[t] = {"tree": t, "feature": "", "tasks": [], "since": r["utc"]}
            else:
                trees[t] = {"tree": t, "feature": ts[0][0], "tasks": [x for _, x in ts], "since": r["utc"]}
    return {"trees": sorted(trees.values(), key=lambda x: x["tree"])}


def commit_at(utc):
    return subprocess.check_output(["git", "-C", CLONE, "rev-list", "-1", "--first-parent", f"--before={utc}", "origin/main"],
                                   text=True).strip()


def open_boxes(world):
    out = {}
    for d in os.listdir(os.path.join(world, "specs")):
        p = os.path.join(world, "specs", d, "tasks.md")
        key = re.match(r"\d*", d).group(0)
        if not key or not os.path.isfile(p):
            continue
        with open(p) as f:
            for line in f:
                m = re.match(r"\s*- \[ \] (T\d+)", line)
                if m:
                    out.setdefault(key, set()).add(m.group(1))
    return out


def build(utc, world, policy_add=None, policy_file=None):
    if os.path.exists(world):
        shutil.rmtree(world)
    os.makedirs(world)
    sha = commit_at(utc)
    names = subprocess.check_output(["git", "-C", CLONE, "ls-tree", "-r", "--name-only", sha, "--", "specs", "Makefile", "dev",
                                     "rust/parked"], text=True).split("\n")
    paths = [n for n in names if KEEP.match(n)]
    arch = subprocess.run(["git", "-C", CLONE, "archive", sha, "--", *paths], capture_output=True, check=True).stdout
    subprocess.run(["tar", "-x", "-C", world], input=arch, check=True)
    subprocess.run(["git", "init", "-q", world], check=True)
    g = os.path.join(world, ".git")
    pol = os.path.join(world, "dev/builder-policy.txt")
    os.makedirs(os.path.dirname(pol), exist_ok=True)
    if policy_file:
        shutil.copy(policy_file, pol)
    elif not os.path.exists(pol):
        shutil.copy(TODAY_POLICY, pol)
    if policy_add:
        with open(pol, "a") as f:
            f.write(policy_add.rstrip("\n") + "\n")
    pool = rows(COMMON + "/builder-pool.log")
    with open(os.path.join(g, "builder-pool.log"), "w") as f:
        f.writelines(cut(COMMON + "/builder-pool.log", utc))
    with open(os.path.join(g, "builder-pool.json"), "w") as f:
        json.dump(registry(pool, utc), f, indent=2)
    for name in ("task-starts.jsonl", "set-downs.jsonl"):
        with open(os.path.join(g, name), "w") as f:
            f.writelines(cut(os.path.join(COMMON, name), utc))
    os.makedirs(os.path.join(g, "l7r-lane"), exist_ok=True)
    for name in ("lane.jsonl", "repairs.jsonl"):
        with open(os.path.join(g, "l7r-lane", name), "w") as f:
            f.writelines(cut(os.path.join(COMMON, "l7r-lane", name), utc))
    # a done ref for each task handed in before utc whose box is still open in the world's checkout (the ref goes at its landing)
    opened = open_boxes(world)
    subprocess.run(["git", "-C", world, "-c", "user.name=replay", "-c", "user.email=replay@localhost", "commit", "-q",
                    "--allow-empty", "-m", "replay"], check=True)
    head = subprocess.check_output(["git", "-C", world, "rev-parse", "HEAD"], text=True).strip()
    refs = set()
    for r in pool:
        if r.get("utc", "") >= utc:
            break
        if r["event"] == "done":
            for k, t in tasks_of(r["detail"]):
                if t in opened.get(k, ()):
                    refs.add(f"{k}-{t}")
    for ref in sorted(refs):
        subprocess.run(["git", "-C", world, "update-ref", f"refs/l7r/done/{ref}", head], check=True)
    return sha, sorted(refs)


def ask(world):
    env = dict(os.environ, L7R_BUILDERS="4")
    p = subprocess.run([BIN, "builder-next", ""], cwd=world, capture_output=True, text=True, env=env)
    return p.returncode, p.stdout, p.stderr


def main():
    a = sys.argv[1:]
    opt = {}
    for flag in ("--policy-add", "--policy-file"):
        if flag in a:
            i = a.index(flag)
            opt[flag] = a[i + 1]
            del a[i:i + 2]
    if a[0] == "world":
        sha, refs = build(a[1], a[2], opt.get("--policy-add"), opt.get("--policy-file"))
        code, out, err = ask(a[2])
        print(sha, len(refs), "done refs")
        print(out)
        print(err, file=sys.stderr)
        return
    since, until, dest = a[1], a[2], a[3]
    work = os.path.join(os.path.dirname(os.path.abspath(dest)), "world")
    pool = rows(COMMON + "/builder-pool.log")
    briefs = [r for r in pool if r["event"] == "brief" and since <= r["utc"] < until]
    with open(dest, "w") as f:
        for n, r in enumerate(briefs):
            sha, refs = build(r["utc"], work, opt.get("--policy-add"), opt.get("--policy-file"))
            code, out, err = ask(work)
            f.write(json.dumps({"brief": r, "commit": sha, "done_refs": len(refs), "code": code, "out": out, "err": err}) + "\n")
            f.flush()
            print(n + 1, len(briefs), r["utc"], r["detail"], file=sys.stderr)
    shutil.rmtree(work, ignore_errors=True)


if __name__ == "__main__":
    main()
