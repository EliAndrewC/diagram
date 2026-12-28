# Usage, in a tree of the repository: python3 -I count.py [<UTC time the row was kept since>]
# Of the small changes kept to be judged after landing: those that change no process rule, by their field and by the cards of their commit.
import collections, glob, json, re, subprocess, sys

since = sys.argv[1] if len(sys.argv) > 1 else ""
common = subprocess.run(["git", "rev-parse", "--path-format=absolute", "--git-common-dir"], capture_output=True, text=True).stdout.strip()
card = re.compile(r"docs/process/[^/]+/CLAUDE\.md")
n = collections.Counter()
for path in sorted(glob.glob(common + "/l7r-hand-fixes/*.json")):
    row = json.load(open(path))
    if not row.get("small") or row["kept"] < since:
        continue
    if not row["rule"] or any(p.strip(" '").startswith(("changes", "adds")) for p in row["rule"].split(";")):
        n["changes a rule by its field, or names none"] += 1
        continue
    n["field changes no rule"] += 1
    files = subprocess.run(["git", "show", "--format=", "--name-only", row["commit"]], capture_output=True, text=True).stdout.split()
    if any(card.fullmatch(f) for f in files):
        n["  of these, touches a card"] += 1
        continue
    n["LET OFF"] += 1
    verdict = row.get("verdict") or {}
    n["  judged"] += bool(verdict)
    n["  blocked"] += verdict.get("verdict") == "BLOCKED"
    more = '"asks_more": true' in json.dumps(verdict)
    n["  an attempt asks more of the work"] += more
    if more:
        print("asks more:", row["subject"])
    if row.get("sum") and verdict:
        on = [d for d in verdict["decisions"] if d.get("id", "").startswith("Should take")]
        n["  sums judged"] += 1
        n["  sums refused"] += any(d.get("ruling") == "NOT LEGITIMATE" for d in on)
for what, count in n.items():
    print(count, what)
