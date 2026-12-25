# The searches of red batches, read from the lane's log (argv 1): validation's runs red in no unit and the batches they fell in, its
# ends on a whole candidate, and promotion's runs of a hook suite by name with the changes spared and ejected on one.
import collections, json, sys

BUILT = "2026-12-20T22:54:29Z"  # 499 T34's commit, 880721278b; 499 T35's is 50 minutes older
SUITE = "2026-12-21T00:00:00Z"  # the day of 499 T04's commit, 6eae17e29e
rows = []
for line in open(sys.argv[1], errors="replace"):
    try:
        row = json.loads(line)
    except ValueError:
        continue
    if isinstance(row, dict) and "utc" in row:
        rows.append(row)
print("window", rows[0]["utc"], rows[-1]["utc"], sep="\t")
runs = [r for r in rows if r["event"] == "run" and r.get("tier") != "check" and "batch" in r]
print("validation's last run", runs[-1]["batch"], runs[-1]["utc"], sep="\t")
for name, keep in (("before", lambda r: r["utc"] < BUILT), ("since", lambda r: r["utc"] >= BUILT)):
    mine = [r for r in runs if keep(r)]
    none = [r for r in mine if r["code"] != 0 and r.get("red") == []]
    print(f"validation runs {name}", len(mine), "batches", len({r["batch"] for r in mine}), sep="\t")
    print(f"red in no unit {name}", len(none), sep="\t")
    for b, n in collections.Counter(r["batch"] for r in none).most_common(6):
        all_of = [r for r in mine if r["batch"] == b]
        print(f"  {b}", f"{n} of {len(all_of)} runs", all_of[0]["utc"], all_of[-1]["utc"], sep="\t")
for r in rows:
    if r["event"] == "whole":
        print("ended whole", r["batch"], r["repair"], r["utc"], sep="\t")
tier = [r for r in rows if r.get("tier") == "check" and r["utc"] >= SUITE]
named = [r for r in tier if r["event"] == "run" and any("HOOKS_NAMED=" in c["target"] for c in r.get("checks") or [])]
print("promotion runs naming a suite", len(named), sep="\t")
for r in named:
    print("  named", r["id"], "red" if r["code"] else "green", "before" if r.get("before") else f"k {r.get('k')}", r["utc"], sep="\t")
print("changes spared", sum(r["event"] == "spared" for r in rows), sep="\t")
