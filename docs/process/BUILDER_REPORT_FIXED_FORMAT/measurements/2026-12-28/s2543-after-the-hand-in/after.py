# What the fix builders started since a time did with their report's text round the hand-in, read in the pool trees' transcripts.
# Run: python3 -I after.py <ISO UTC> [<ISO UTC to end before>]
import collections, glob, json, os, re, sys

since, until = sys.argv[1], (sys.argv[2:] + ["9"])[0]
count = collections.Counter()
for path in glob.glob(os.path.expanduser("~/.claude/projects/-diagram--worktrees-b*/*.jsonl")):
    uses, said, first, start = [], {}, None, None
    if not os.path.isfile(path):  # a transcript swept away meanwhile
        continue
    for line in open(path, errors="replace"):
        try:
            row = json.loads(line)
        except ValueError:
            continue
        if not row.get("timestamp"):  # a kept row is a copy of another
            continue
        start = start or row["timestamp"]
        if not since <= start < until:
            break
        content = (row.get("message") or {}).get("content")
        if row.get("type") == "user" and first is None:
            first = json.dumps(content)
        for b in content if isinstance(content, list) else []:
            if b.get("type") == "tool_use":
                uses.append((row["message"]["id"], b))
            if b.get("type") == "tool_result":
                said[b["tool_use_id"]] = json.dumps(b.get("content"))
    if not start or not since <= start < until or "KIND=fix" not in (first or ""):
        continue
    ins = [i for i, (_, b) in enumerate(uses) if "make builder-done" in b["input"].get("command", "")]
    if not ins:
        continue
    count["builders that ran a hand-in"] += 1
    text = lambda b: json.dumps(b["input"])
    # the report's text: a STATE: field and FOR THE SESSION:, not a line of it changed
    whole = lambda b: b["name"] in ("Bash", "Write") and "STATE:" in text(b) and "FOR THE SESSION:" in text(b) and "l7r-handoffs" not in text(b)
    held = [i for i in ins if whole(uses[i][1])]
    beside = any(m == uses[i][0] and j != i and whole(b) for i in ins for j, (m, b) in enumerate(uses))
    count["text in a call beside the hand-in's"] += beside
    count["text in the hand-in's own command"] += bool(held)
    bad = lambda i: re.search(r"BLOCKED|refused - |refused by|STOPPED|the hand-in goes on|Error \d", said.get(uses[i][1]["id"], ""))
    count["sent the text again after a refused hand-in"] += any(bad(i) and any(whole(b) for _, b in uses[i + 1:]) for i in held)
    last = ins[-1]
    if bad(last):
        continue
    count["whose last hand-in went through"] += 1
    later = [b for m, b in uses[last + 1:] if m != uses[last][0] and ("l7r-reports" in text(b) or "STATE:" in text(b))]
    count["wrote the commit into the report afterwards"] += bool(later) and bool(re.search(r"\b[0-9a-f]{10}\b", " ".join(map(text, later))))
for name, n in count.items():
    print(n, name)
