# The tasks built in a compiling builder's tree whose commit on staging changed documents alone: `docs/`, `specs/`, `research/` or `.md`.
# Usage, in any tree of the clone: python3 docs-only.py <since, as 2026-12-22T18> [<until>]
# A take of the pool's log is joined to the commits whose subject opens with its task (`S12: ` or `498 T14: `).
import json, os, re, subprocess, sys

since, until = sys.argv[1], (sys.argv[2:] or ["9999"])[0]
git = lambda *a: subprocess.run(["git", *a], capture_output=True, text=True, check=True).stdout
common = git("rev-parse", "--path-format=absolute", "--git-common-dir").strip()
tasks = set()
for line in open(os.path.join(common, "builder-pool.log"), errors="replace"):
    try:
        row = json.loads(line)
    except ValueError:
        continue
    if row.get("event") != "take" or not since <= row["utc"] < until or "/light" in row["tree"]:
        continue
    feature, _, ids = row["detail"].partition(" ")
    for task in re.findall(r"[ST]\d+", ids):
        tasks.add(task if task[0] == "S" else f"{feature} {task}")
changed = {}
for commit in git("log", "staging", "--no-merges", "--name-only", f"--since={since[:10]}", "--format=%x00%s").split("\0")[1:]:
    subject, *files = [l for l in commit.split("\n") if l]
    opens = re.match(r"(S\d+|\d+ T\d+)\b", subject)
    if opens and files:
        changed.setdefault(opens[1], set()).update(files)
document = lambda f: f.endswith(".md") or (f.startswith(("docs/", "specs/", "research/")) and not f.startswith("docs/settings/"))
landed = sorted(tasks & changed.keys())
alone = [t for t in landed if all(map(document, changed[t]))]
print(f"built in a compiling tree and on staging\t{len(landed)}\nof them, documents alone\t{len(alone)}\ntheir tasks\t{', '.join(alone)}")
