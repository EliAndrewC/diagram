# Each past commit that moved a make file, put to `l7r-gate check make-lists` as its builder would have been: a scratch repository holds
# the files as the commit's parent had them, then as the commit left them. Prints each commit refused, and the counts.
# Run: python3 -I past.py <the repository> <a built l7r-gate> <an empty scratch directory> <since>
import json
import os
import re
import subprocess
import sys

repo, gate, scratch, since = sys.argv[1:5]
PIECES = "scripts/make"
TABLE = "rust/gate/crates/core/src/via_make.rs"
OLD_FORMS = "rust/gate/src/tests/operations.rs"
FORMS = "rust/gate/crates/core/make-forms.json"


def git(where, *args):
    return subprocess.run(["git", "-C", where, *args], capture_output=True, text=True)


def shown(commit, path):
    got = git(repo, "show", f"{commit}:{path}")
    return got.stdout if got.returncode == 0 else None


def here(path):
    with open(os.path.join(repo, path)) as text:
        return text.read()


# The files the check reads, as `commit` had them; the forms out of the Rust constant they stood in, or, before there was one, both lists
# of commands as they are today, so that the commit's targets are judged as they were. None where the make files had no index yet.
def state(commit):
    names = git(repo, "ls-tree", "--name-only", commit, PIECES + "/").stdout.split()
    files = {n: shown(commit, n) for n in names if n.endswith((".mk", "CLAUDE.md"))}
    source = shown(commit, OLD_FORMS) or ""
    table = shown(commit, TABLE)
    if PIECES + "/CLAUDE.md" not in files:
        return None
    if "const FORMS" not in source or table is None:
        files[FORMS], files[TABLE] = here(FORMS), here(TABLE)
        return files
    body = source.split("const FORMS", 1)[1].split("\n];", 1)[0]
    groups = re.findall(r'\(\s*"((?:[^"\\]|\\.)*)",\s*&\[(.*?)\]', body, re.S)
    files[FORMS] = json.dumps({why: re.findall(r'"([^"]*)"', forms) for why, forms in groups})
    files[TABLE] = table
    return files


def put(root, files):
    for path, text in files.items():
        at = os.path.join(root, path)
        os.makedirs(os.path.dirname(at), exist_ok=True)
        with open(at, "w") as out:
            out.write(text)


commits = git(repo, "log", "--no-merges", "--format=%h", f"--since={since}", "develop", "--", f"{PIECES}/*.mk").stdout.split()
asked = refused = unread = 0
for commit in commits:
    before, after = state(commit + "^"), state(commit)
    if before is None or after is None:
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
    env = {k: v for k, v in os.environ.items() if k != "L7R_DELTA_BASE"}
    got = subprocess.run([gate, "check", "make-lists", "--delta", root], capture_output=True, text=True, cwd=root, env=env)
    asked += 1
    if got.returncode:
        refused += 1
        print(commit, git(repo, "log", "-1", "--format=%s", commit).stdout[:90].strip())
        print("   ", got.stderr.strip()[:700])
print(f"commits {len(commits)}, asked {asked}, refused {refused}, with no list to read {unread}")
