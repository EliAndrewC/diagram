# 477 T631's "before" figures: per UTC day from 2026-12-10, the pool log's takes, hand-ins, count refusals and memory refusals
# (by why), and memwatch's notices saying "memguard killed" by their files' day. Read-only.
# Run: python3 before.py "$(git rev-parse --git-common-dir)"
import collections, datetime, glob, json, os, sys

common = sys.argv[1]
days = collections.defaultdict(collections.Counter)
for line in open(os.path.join(common, "builder-pool.log"), errors="replace"):
    try:
        v = json.loads(line)
    except ValueError:
        continue
    utc = v.get("utc", "")
    if utc < "2026-12-10":
        continue
    event = v.get("event")
    if event == "done" and v.get("handed_in"):
        event = "hand-in"
    if event in ("take", "hand-in", "count-refused", "memory-refused"):
        days[utc[:10]][event] += 1
        if event == "memory-refused":
            days[utc[:10]]["memory-refused:" + v.get("why", "")] += 1
print("pool log (builder-pool.log), events by UTC day, 2026-12-10 on:")
for d in sorted(days):
    print(d, dict(sorted(days[d].items())))
kills = collections.Counter()
for f in glob.glob(os.path.expanduser("~/.claude/memwatch/events/*.txt")):
    if "memguard killed" in open(f, errors="replace").read():
        kills[datetime.datetime.fromtimestamp(os.path.getmtime(f), datetime.UTC).strftime("%Y-%m-%d")] += 1
print("memguard kills (memwatch notices saying 'memguard killed', by file time, UTC day):", dict(sorted(kills.items())))
