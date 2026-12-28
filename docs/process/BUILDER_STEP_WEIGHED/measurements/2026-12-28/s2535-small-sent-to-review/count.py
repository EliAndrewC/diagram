# Of the standalone tasks handed in on `staging` between two dates with no more than one commit, how many changed under 100 code
# lines, and of those how many say `**Small change.**` and how many had a plan review instead.
# Run: python3 -I count.py <since> <until>, in the repository.
import json, re, subprocess, sys

def git(*a):
    return subprocess.run(["git", *a], capture_output=True, text=True, errors="replace").stdout

common = git("rev-parse", "--path-format=absolute", "--git-common-dir").strip()
reviews = json.load(open(f"{common}/l7r-plan-reviews/standalone-tasks.json"))["tasks"]
TEST = re.compile(r"(?:^|/)(?:tests?|benches|fixtures)/|(?:^|/|_)tests?\.(?:rs|sh)$")
PROSE = re.compile(r"^(?:specs/|dev/|docs/(?!settings/|instructions/))|\.json$|^(?!\.claude/|\.settings/|docs/|rust/|scripts/).*\.md$")

def lines(sha):
    path, add, cut = "", 0, 0
    for l in git("show", "--format=", "-U0", "--no-renames", sha).splitlines():
        if l.startswith("diff --git a/"):
            path = l.split(" b/")[-1]
        elif l[:3] not in ("+++", "---") and l[:1] in "+-" and l and not TEST.search(path) and not PROSE.search(path):
            t = l[1:].strip()
            if t and not t.startswith("//" if path.endswith(".rs") else "#"):
                add, cut = add + (l[0] == "+"), cut + (l[0] == "-")
    return max(add, cut)

commits = {}
for row in git("log", "--no-merges", f"--since={sys.argv[1]}", f"--until={sys.argv[2]}", "--format=%H %s", "staging").splitlines():
    sha, subject = row.split(" ", 1)
    m = re.match(r"(S\d+): ", subject)
    if m:
        commits.setdefault(m[1], []).append(sha)
n = dict(one_commit=0, under=0, small=0, reviewed=0, neither=0)
sent = []
for task, shas in commits.items():
    if len(shas) != 1:
        continue
    n["one_commit"] += 1
    size = lines(shas[0])
    if size >= 100:
        continue
    n["under"] += 1
    text = git("grep", "-h", "-F", "**Small change.**", "staging", "--", f"specs/*/{task}.md")
    if text:
        n["small"] += 1
    elif isinstance(reviews.get(task, {}).get("verdict"), str):
        n["reviewed"] += 1
        sent.append(f"{task}:{size}")
    else:
        n["neither"] += 1
print(n)
print("reviewed, each with its code lines:", " ".join(sent))
