# Counts the discard guard's refusals and escapes by what the command names, from the guard log and its archives.
# Run: python3 -I kinds.py
import glob, json, os, re, tarfile
from collections import Counter

LOG = os.path.expanduser("~/.claude/guard-log")
rows = {}


def take(name, raw):
    if b'"discard"' not in raw:
        return
    try:
        e = json.loads(raw)
    except ValueError:
        return
    if e.get("guard") == "discard" and not (e.get("cwd") or "").startswith("/tmp"):
        rows[os.path.basename(name)] = e


for path in glob.glob(LOG + "/2*.json"):
    with open(path, "rb") as f:
        take(path, f.read())
for path in glob.glob(LOG + "/archive/*.tar.gz"):
    with tarfile.open(path) as t:
        for m in t:
            if m.isfile():
                take(m.name, t.extractfile(m).read())


def kind(c):
    if re.search(r"git\b[^;&|]*(checkout|restore)[^;&|]*--(ours|theirs)", c):
        return "side"
    m = re.search(r"git\b[^;&|\n]*(?:checkout|restore)([^;&|\n]*)", c)
    paths = [w for w in m[1].split() if "/" in w] if m else []
    if paths and all(w.endswith("refs.json") for w in paths):
        return "refs.json alone"
    if re.search(
        r'(-C|cd) *["\']?(/tmp/|\S*l7r-tmp-kept)[^;&|\n]*[;&|\n].*git|git -C (/tmp|\S*l7r-tmp-kept)'
        r"|worktree remove[^;&|\n]*(/tmp/|l7r-tmp-kept)", c, re.S):
        return "scratch tree"
    return "other"


print(min(rows), max(rows))
for rule in ("would-discard-dirty", "discard-ok"):
    of = [e for e in rows.values() if e["rule"] == rule]
    late = [e for e in of if e["utc"] >= "2026-12-18"]
    print(rule, len(of), dict(Counter(kind(e["command"]) for e in of)))
    print("  since 2026-12-18:", len(late), dict(Counter(kind(e["command"]) for e in late)))
