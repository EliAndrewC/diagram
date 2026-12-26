# Counts the replies whose EDIT blocks the page freeze could lose, over every check dispatch on record.
# usage: python3 -I lost.py <the repository's .git directory>    (its output: lost.txt)
import datetime
import json
import os
import re
import sys

GIT = sys.argv[1]
SINCE = datetime.datetime(2026, 12, 9, tzinfo=datetime.timezone.utc).timestamp()
EDIT = re.compile(r"(?sm)^([ \t]*)EDIT[ \t]+(?:\([A-Za-z -]*\)[ \t]+)?`?([^\n`]+?)`?[ \t]*\n\1<<<\n(.*?)\n\1===\n(.*?)\n?\1>>>[ \t]*$")


def page(path):
    m = re.search(r"research/(?:questions|drawing|notes)[^/]*/(\d{4})", path)
    return "q:" + m[1] if m else ""


def undent(t, ind):
    return "\n".join(x[len(ind):] if ind and x.startswith(ind) else x for x in t.split("\n"))


def blocks(t):
    return {(p.strip(), undent(o, i), undent(n, i)) for i, p, o, n in EDIT.findall(t)}


def read(path):
    return open(path, errors="replace").read() if path and os.path.exists(path) else ""


def transcript(path):
    said, end = set(), None
    for line in read(path).splitlines():
        try:
            row = json.loads(line)
        except ValueError:
            continue
        if row.get("timestamp"):
            end = datetime.datetime.fromisoformat(row["timestamp"].replace("Z", "+00:00")).timestamp()
        content = (row.get("message") or {}).get("content") if row.get("type") == "assistant" else None
        for b in content if isinstance(content, list) else []:
            said |= blocks(b.get("text") or (b.get("input") or {}).get("text") or "")
    return said, end


rows = {}
for line in open(os.path.join(GIT, "checks-ended.jsonl"), errors="replace"):
    try:
        row = json.loads(line)
    except ValueError:
        continue
    key = row.get("tid") or row.get("id")
    if "dispatches" in row:
        rows.update(row["dispatches"])
    elif key:
        rows[key] = row.get("row") or row.get("d") or row
rows.update(json.load(open(os.path.join(GIT, "checks-open.json")))["dispatches"])

with_blocks = off_page = transcripts = lacking = outlasted = 0
pages = {}
for key, d in rows.items():
    if not d.get("subjects"):
        continue
    kept = blocks(read(d.get("reply")))
    with_blocks += bool(kept)
    off_page += any(page(p) and page(p) not in d["subjects"] for p, _, _ in kept)
    end = None
    if d.get("transcript") and os.path.exists(d["transcript"]):
        said, end = transcript(d["transcript"])
        transcripts += 1
        lacking += bool(said - kept)
    if d.get("t", 0) > SINCE:
        for s in d["subjects"]:
            pages.setdefault(s, []).append((d["t"], end, bool(kept), key))
for sent in pages.values():
    for t, end, kept, key in sent:
        outlasted += bool(kept and end and any(k != key and u <= end and e and e > end for u, e, _, k in sent))
print("kept replies with EDIT blocks:", with_blocks)
print("   that edit a page the check was not sent on:", off_page)
print("transcripts on disk:", transcripts)
print("   holding a block their kept reply lacks:", lacking)
print("since 2026-12-09, replies with blocks that ended while a sibling sent on the same page still ran, a page each:", outlasted)
