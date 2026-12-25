# The correctness tier's sticks, read from the lane's log (argv 1): snapshots run again at a commit already run red, the ends a
# search could not eject, the carries by hand, and the stalled takings of main. A day is a UTC date.
import collections, json, sys
from datetime import datetime

BUILT = "2026-12-14"  # 477 T500 and T476 on main (arbiter.jsonl's `done` rows)
rows = []
for line in open(sys.argv[1], errors="replace"):
    try:
        row = json.loads(line)
    except ValueError:
        continue
    if isinstance(row, dict) and row.get("utc", "") >= "2026-12-02":
        rows.append(row)
when = lambda r: datetime.fromisoformat(r["utc"].replace("Z", "+00:00"))
tier = [r for r in rows if r.get("tier") == "check"]
print("window", rows[0]["utc"], rows[-1]["utc"], sep="\t")
runs = collections.defaultdict(list)
for r in tier:
    if r["event"] == "snapshot":
        runs[(r["snapshot"], r["develop"])].append(r["utc"])
for name, keep in (("before", lambda u: u < BUILT), ("since", lambda u: u >= BUILT)):
    again = {k: v for k, v in ((k, [u for u in v if keep(u)]) for k, v in runs.items()) if len(v) > 1}
    total = sum(1 for v in runs.values() for u in v if keep(u))
    print(f"snapshots {name} {BUILT}", total, sep="\t")
    print(f"of them, the same commit over the same develop again, {name}", sum(len(v) - 1 for v in again.values()), sep="\t")
    for (s, _), v in sorted(again.items(), key=lambda x: -len(x[1]))[:4]:
        print(f"  {s[:10]}", len(v), v[0], v[-1], sep="\t")
promoted = [r for r in tier if r["event"] == "promoted"]
for r in tier:
    if r["event"] == "owed" and isinstance(r.get("stuck"), str):
        after = next((p for p in promoted if p["utc"] > r["utc"]), None)
        gap = (when(after) - when(r)).total_seconds() / 60 if after else None
        print("stuck", r["id"], r["stuck"][:10], r["utc"], f"{gap:.0f} min to the next promotion" if after else "none since", sep="\t")
for r in rows:
    if r["event"] == "carried-past":
        after = next((p for p in promoted if p["utc"] > r["utc"]), None)
        gap = (when(after) - when(r)).total_seconds() / 60
        print("carried by hand", r["change"][:10], r["utc"], r["ruling"], f"{gap:.0f} min to the next promotion", sep="\t")
said = [r for r in rows if r.get("why") == "main-stalled"]
print("stalled takings said", len(said), "of mains", len({r["main"] for r in said}), sep="\t")
for r in said:
    kind = "filed" if "filed as" in r["line"] else "answered" if "answered it" in r["line"] else "unheld"
    print("main stalled", r["main"][:10], r["repair"], kind, r["utc"], sep="\t")
