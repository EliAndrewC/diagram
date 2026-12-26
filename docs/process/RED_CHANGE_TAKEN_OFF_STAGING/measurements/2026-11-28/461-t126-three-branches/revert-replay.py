# T126: replay D21's revert on the changes main holds. For each change c with a code path, the revert of c is tried at the
# commit K changes later (git merge-tree, base c, ours the later commit, theirs c's parent: what `git revert` merges), with no
# checkout. Counted: reverts that stop, and on which kind of path - code, or the record (specs/ and the review ledger).
import subprocess, sys
repo, K = sys.argv[1], int(sys.argv[2])
def run(*a):
    return subprocess.run(["git", "-C", repo, *a], capture_output=True, text=True)
shas = run("log", "--first-parent", "--no-merges", "--reverse", "--since=2026-11-27T19:41:00Z", "--format=%H", "3a02076f82").stdout.split()
REC = ("specs/", "dev/review-ledger.md")
SKIP = ("dev/measurements/", "docs/make-targets.html")
rows = []
for sha in shas:
    paths = run("diff-tree", "--no-commit-id", "--name-only", "-r", sha).stdout.splitlines()
    if any(not p.startswith(REC + SKIP) for p in paths):
        rows.append(sha)
tried = stop_code = stop_rec = stop_any = rec_only = 0
for i, c in enumerate(rows[:-K]):
    tip = rows[i + K]
    r = run("merge-tree", "--write-tree", "--name-only", "--merge-base=" + c, tip, c + "^")
    tried += 1
    if r.returncode == 0:
        continue
    out = r.stdout.splitlines()
    files = []
    for line in out[1:]:
        if not line.strip():
            break
        files.append(line.strip())
    code = [f for f in files if not f.startswith(REC + SKIP)]
    rec = [f for f in files if f.startswith(REC)]
    stop_any += 1
    stop_code += bool(code)
    stop_rec += bool(rec)
    rec_only += bool(rec) and not code
print(f"K={K}: reverts tried {tried}; stopped {stop_any}; stopped on a code path {stop_code}; on a specs/ or ledger path {stop_rec}; on the record alone {rec_only}")
