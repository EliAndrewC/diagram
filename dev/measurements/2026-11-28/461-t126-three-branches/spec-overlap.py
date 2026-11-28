# T126: how often would a WHOLE-commit revert (its files under specs/ and the review ledger too) meet a later change?
# The same read as overlap.py, over the paths overlap.py leaves out.
import subprocess, sys
repo = sys.argv[1]
def git(*a):
    return subprocess.run(["git", "-C", repo, *a], capture_output=True, text=True).stdout
log = git("log", "--first-parent", "--no-merges", "--reverse", "--since=2026-11-27T19:41:00Z",
          "--format=%H", "origin/main").split()
rows = []
for sha in log:
    paths = git("diff-tree", "--no-commit-id", "--name-only", "-r", sha).splitlines()
    code = [p for p in paths if not p.startswith(("specs/", "dev/review-ledger.md", "dev/measurements/", "docs/make-targets.html"))]
    rec = {p for p in paths if p.startswith("specs/") or p == "dev/review-ledger.md"}
    if code:
        rows.append(rec)
print("changes with a code path:", len(rows), "- of them with a path under specs/ or the review ledger:", sum(1 for r in rows if r))
for k in (1, 3, 5):
    hit = sum(1 for i, a in enumerate(rows) if a & set().union(*rows[i + 1:i + 1 + k], set()))
    print(f"a change sharing a specs/ or ledger file with one of the next {k}: {hit} of {len(rows)} ({100*hit/len(rows):.0f}%)")
