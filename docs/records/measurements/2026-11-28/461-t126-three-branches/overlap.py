# T126: how often would a revert of one hand-in meet a later hand-in on the same file?
# Reads the changes the lane pushed (origin/main, first-parent, since the lane's first hand-in), in order.
import subprocess, sys
repo = sys.argv[1]
def git(*a):
    return subprocess.run(["git", "-C", repo, *a], capture_output=True, text=True).stdout
log = git("log", "--first-parent", "--no-merges", "--reverse", "--since=2026-11-27T19:41:00Z",
          "--format=%H%x09%s", "origin/main").splitlines()
SPEC = ("specs/", "dev/review-ledger.md", "dev/measurements/", "docs/make-targets.html")
rows = []
for line in log:
    sha, subj = line.split("\t", 1)
    paths = [p for p in git("diff-tree", "--no-commit-id", "--name-only", "-r", sha).splitlines()]
    code = {p for p in paths if not p.startswith(SPEC)}
    if code:
        rows.append((sha, subj, code))
print("commits on origin/main since 2026-11-27T19:41Z, first-parent, no merges:", len(log))
print("of them with a path outside specs/, the ledger, the records and the generated page:", len(rows))
for k in (1, 3, 5, 10):
    hit = 0
    for i, (_, _, a) in enumerate(rows):
        later = set().union(*[c for _, _, c in rows[i + 1:i + 1 + k]]) if rows[i + 1:i + 1 + k] else set()
        if a & later:
            hit += 1
    print(f"a change sharing such a file with one of the next {k}: {hit} of {len(rows)} ({100*hit/len(rows):.0f}%)")
