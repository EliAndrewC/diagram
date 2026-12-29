# Each past commit that moved a make file, put to `l7r-gate check make-lists` as its builder would have been, every file the check reads
# as the commit's parent had it and then as the commit left it. Prints each commit refused, and the counts, with those that changed the
# set of the gate's verbs told apart.
# Run: python3 -I past.py <the repository> <a built l7r-gate-checks> <an empty scratch directory> <since>
import os
import re
import subprocess
import sys

repo, gate, scratch, since = sys.argv[1:5]
READ = ["scripts/make/", "rust/gate/programs/", "rust/gate/src/tests/operations.rs"]
READ += ["scripts/gates/l7r-gate.sh", "rust/gate/crates/core/src/via_make.rs", "rust/gate/crates/core/make-forms.json"]


def git(where, *args):
    return subprocess.run(["git", "-C", where, *args], capture_output=True, text=True).stdout


def state(commit):
    names = git(repo, "ls-tree", "-r", "--name-only", commit, "--", *READ).split()
    wanted = [n for n in names if not n.startswith("rust/gate/programs/") or n.endswith("/src/lib.rs")]
    return {n: git(repo, "show", f"{commit}:{n}") for n in wanted}


def verbs(files):
    out = set()
    for name, text in files.items():
        if name.startswith("rust/gate/programs/") and "pub const VERBS" in text:
            table = text.split("pub const VERBS", 1)[1].split("];", 1)[0]
            out |= set(re.findall(r'"([^"]+)"', table))
    return out


def put(root, files):
    for path, text in files.items():
        at = os.path.join(root, path)
        os.makedirs(os.path.dirname(at), exist_ok=True)
        with open(at, "w") as out:
            out.write(text)


FORMS = "rust/gate/crates/core/make-forms.json"
commits = git(repo, "log", "--no-merges", "--format=%h", f"--since={since}", "--all", "--", "scripts/make/*.mk").split()
asked = refused = unread = moved = 0
for commit in commits:
    before, after = state(commit + "^"), state(commit)
    if FORMS not in before or FORMS not in after:
        unread += 1
        continue
    root = os.path.join(scratch, commit)
    os.makedirs(root)
    git(root, "init", "-q")
    put(root, before)
    git(root, "add", "-A")
    git(root, "-c", "user.name=x", "-c", "user.email=x@x", "commit", "-qm", "before")
    for gone in set(before) - set(after):
        os.remove(os.path.join(root, gone))
    put(root, after)
    env = {k: v for k, v in os.environ.items() if k not in ("L7R_DELTA_BASE", "L7R_TREE_READ")}
    got = subprocess.run([gate, "check", "make-lists", "--delta", root], capture_output=True, text=True, cwd=root, env=env)
    asked += 1
    moved += verbs(before) != verbs(after)
    if got.returncode:
        refused += 1
        print(commit, git(repo, "log", "-1", "--format=%s", commit)[:90].strip())
        print("   ", got.stderr.strip()[:700])
print(f"commits {len(commits)}, asked {asked}, of them {moved} that moved a verb, refused {refused}, with no list to read {unread}")
