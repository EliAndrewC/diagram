"""472 T01 (f), (c): the static-runs and context-cap guards' firings, by day and rule.

Reads ~/.claude/guard-log/*.json (one firing a file). Usage: python3 -I guardlog.py [SINCE_PREFIX]
SINCE_PREFIX is a file-name prefix like 20261121T05 (UTC); files sort by time.
"""
import collections, json, os, sys

D = os.path.expanduser("~/.claude/guard-log")
since = sys.argv[1] if len(sys.argv) > 1 else "20261121T053118"
want = {"static-runs", "context-cap"}
by = collections.Counter()
day = collections.Counter()
for name in sorted(os.listdir(D)):
    if name < since:
        continue
    try:
        with open(os.path.join(D, name)) as fh:
            d = json.load(fh)
    except Exception:
        continue
    g = d.get("guard")
    if g not in want:
        continue
    k = (g, d.get("event"), d.get("rule"))
    by[k] += 1
    day[(name[:8],) + k] += 1
for k, v in sorted(by.items()):
    print(v, *k)
print("--- by day")
for k, v in sorted(day.items()):
    print(*k, v)
