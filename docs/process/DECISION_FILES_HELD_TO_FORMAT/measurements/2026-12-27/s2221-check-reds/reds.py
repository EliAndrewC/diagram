# The builders' runs of make builder-checks between two times (python3 -I reds.py <since> <until>, UTC, 2026-12-26T17:00), read from
# their transcripts: the runs that stopped before compiling, by what refused, one run counted once a cause.
import collections, glob, json, os, re, sys, datetime

SINCE, UNTIL = sys.argv[1:3]
began = datetime.datetime.fromisoformat(SINCE + "+00:00").timestamp()
CAUSES = [
    ("a test naming no rule", "names no rule of its card"),
    ("a rule in full in its own decision's files", "in its own decision's files"),
    ("an assert's message on its own line", "stands on a line of its own"),
    ("a file over its size", "md-size: docs/"),
]
runs, seen = [], set()
for f in glob.glob(os.path.expanduser("~/.claude/projects/-diagram--worktrees-*/**/*.jsonl"), recursive=True):
    if os.path.getmtime(f) < began:
        continue
    calls = {}
    for line in open(f, errors="replace"):
        try:
            d = json.loads(line)
        except ValueError:
            continue
        content = (d.get("message") or {}).get("content")
        for b in content if isinstance(content, list) else []:
            if b.get("type") == "tool_use" and b.get("name") == "Bash":
                if re.search(r"make\s[^\n|;]*builder-checks", b["input"].get("command", "")):
                    calls[b["id"]] = d.get("timestamp", "")
            elif b.get("type") == "tool_result" and b.get("tool_use_id") in calls:
                i = b["tool_use_id"]
                if i in seen or not SINCE <= calls[i] < UNTIL:
                    continue
                seen.add(i)
                x = b.get("content") or ""
                runs.append((f, x if isinstance(x, str) else "\n".join(y.get("text", "") for y in x)))
red = [(f, x) for f, x in runs if "stopped before compiling" in x]
sessions = {f for f, _ in runs}
print(f"{len(runs)} runs in {len(sessions)} sessions; {len(red)} stopped before compiling")
for name, words in CAUSES:
    hit = [f for f, x in red if words in x]
    print(f"{len(hit)} runs, {len(set(hit))} sessions: {name}")
print(f"{sum('rules, now bare)' in x for _, x in runs)} runs in which the check wrote a rule bare")
