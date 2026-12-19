# 489 T84: the takings main-to-staging that stopped since 2026-12-08, and the two clean ones that held copies, taken again by the BUILT
# tool (`l7r-gate land --take-main`, the carry's rules and all) in a shared clone under the scratch directory given, its lane log and
# pool log the real ones' lines up to that moment. Nothing outside the scratch directory is written. Run: python3 replay_tool.py <scratch> <l7r-gate.sh>
import collections
import json
import os
import re
import subprocess
import sys

SRC = "/diagram/.git"
scratch, tool = os.path.abspath(sys.argv[1]), os.path.abspath(sys.argv[2])
# no remote and no backup push: a taking starts one, and the clone's origin would be the real repository
os.environ["SYNC_BACKUP"] = "off"
clone, tree = scratch + "/clone", scratch + "/tree"


def run(*a, cwd=clone):
    p = subprocess.run(a, cwd=cwd, capture_output=True, text=True, errors="replace")
    return p.returncode, p.stdout.strip(), p.stderr.strip()


def lines(name):
    return [json.loads(x) for x in open(f"{SRC}/l7r-lane/{name}")]


run("git", "clone", "-q", "--shared", "--no-checkout", SRC, clone, cwd=scratch)
run("git", "remote", "remove", "origin")
assert run("git", "remote")[1] == ""
for k, v in (("user.name", "r"), ("user.email", "r@r"), ("core.hooksPath", "/dev/null")):
    run("git", "config", k, v)
repairs = {v["repair"]: v for v in lines("repairs.jsonl") if v.get("repair") and "attempt" in v and v["utc"] >= "2026-12-08"}
lane = lines("lane.jsonl")
pool = [x for x in open(f"{SRC}/builder-pool.log") if x.startswith("{")]
tally = collections.Counter()
for v in lane:
    if v["event"] != "take-main" or v["utc"] < "2026-12-08":
        continue
    main, stopped = v["main"], "conflict" in v
    side = re.search(r"into staging ([0-9a-f]+)", repairs[v["repair"]]["attempt"]).group(1) if stopped else v["to"] + "^1"
    side = run("git", "-C", "/diagram", "rev-parse", side, cwd=scratch)[1]
    if not stopped:
        ask = ("git", "-C", "/diagram", "log", "--no-merges", "--format=%an%x00%at%x00%s")
        theirs, ours = (set(run(*ask, s, cwd=scratch)[1].splitlines()) for s in (f"{side}..{main}", f"{main}..{side}"))
        if not theirs & ours:
            continue
    for ref, at in (("refs/heads/staging", side), ("refs/remotes/origin/main", main)):
        rc, _, err = run("git", "update-ref", ref, at)
        assert rc == 0, err
    if not os.path.isdir(tree):
        rc, _, err = run("git", "worktree", "add", "-q", "--detach", tree, side)
        assert rc == 0, err
    run("git", "checkout", "-q", "-f", "--detach", side, cwd=tree)
    run("git", "clean", "-fdxq", cwd=tree)
    os.makedirs(clone + "/.git/l7r-lane", exist_ok=True)
    with open(clone + "/.git/l7r-lane/lane.jsonl", "w") as out:
        out.writelines(json.dumps(x) + "\n" for x in lane if x["utc"] < v["utc"])
    with open(clone + "/.git/builder-pool.log", "w") as out:
        out.writelines(x for x in pool if json.loads(x).get("utc", "9") < v["utc"])
    if os.path.exists(clone + "/.git/l7r-lane/repairs.jsonl"):
        os.remove(clone + "/.git/l7r-lane/repairs.jsonl")
    rc, out, err = run(tool, "land", "--take-main", cwd=tree)
    copies = "as copies of main's" in out or None
    moved = run("git", "diff", "--name-only", side, "refs/heads/staging")[1].splitlines() if rc == 0 else []
    end = {0: "taken", 3: "stops"}.get(rc, "refused")
    tally["stopped" if stopped else "clean", end, "by steps" if copies else "-"] += 1
    said = (out if rc == 0 else err).splitlines()
    print(v["utc"][:16], v.get("repair", "(clean)"), end, f"{len(moved)} path(s) changed on staging", (said[-1] if said else "")[:900], flush=True)
for k, n in sorted(tally.items()):
    print(*k, n)
