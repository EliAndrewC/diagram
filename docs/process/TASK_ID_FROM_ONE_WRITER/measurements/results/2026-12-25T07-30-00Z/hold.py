# seconds from a Bash call that runs `make task-add` alone to its result, over the transcripts named on stdin: an upper bound on how
# long one filing holds its feature's lock, since the call's waits, its hooks and the tool's start are inside it
import json, os, re, sys
from datetime import datetime
at = lambda s: datetime.fromisoformat(s.replace("Z", "+00:00")).timestamp()
secs, seen, refused = [], set(), {}
for f in sys.stdin.read().split("\n"):
    if not f:
        continue
    calls = {}
    try:
        lines = open(f, errors="replace").readlines()
    except FileNotFoundError:
        continue  # swept while this ran
    for line in lines:
        if "make task-add" not in line and not any(i in line for i in calls):
            continue
        try:
            row = json.loads(line)
        except ValueError:
            continue
        content = (row.get("message") or {}).get("content")
        for part in content if isinstance(content, list) and "timestamp" in row else []:
            if part.get("type") == "tool_use":
                cmd = str((part.get("input") or {}).get("command", ""))
                if len(re.findall(r"\bmake\b", cmd)) == 1 and re.search(r"\bmake task-add\b", cmd):
                    calls[part["id"]] = at(row["timestamp"])
            elif part.get("type") == "tool_result" and part.get("tool_use_id") in calls:
                start = calls.pop(part["tool_use_id"])
                if part["tool_use_id"] in seen:
                    continue  # a resumed session's copy of the call
                seen.add(part["tool_use_id"])
                held = re.search(r"another make task-add of (\S+) still holds \S+ after ([\d.]+) s", str(part.get("content")))
                if held:
                    key = (row["timestamp"][:10], held[1], held[2])
                    refused[key] = refused.get(key, 0) + 1
                if re.search(r"T\d+ filed", str(part.get("content"))):
                    secs.append(at(row["timestamp"]) - start)
secs.sort()
n = len(secs)
pick = lambda q: round(secs[min(n - 1, int(q * n))], 1)
print("filings", n, "median", pick(.5), "p90", pick(.9), "p99", pick(.99), "longest", pick(1), "past 120 s", sum(s > 120 for s in secs))
print("refused at the lock's wait", sum(refused.values()))
for (day, feature, wait), count in sorted(refused.items()):
    print(day, feature, "after", wait, "s:", count)
