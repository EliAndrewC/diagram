# The misses that past looks filed over a task's mean of `make pace-report`, each beside the standard error that the same line prints since S2714.
# python3 -I past.py <repository> <git common directory>
import glob, json, re, sys

repo, common = sys.argv[1:]
rows = [json.loads(l) for l in open(f"{common}/l7r-lane/pace.jsonl")]
rows = [r for r in rows if r.get("utc") and "tasks" in r]
only = re.compile(r"crate-times-usual|work-min|small-")  # a task without one of these says nothing of it
for path in sorted(glob.glob(f"{repo}/docs/process/*/measurements/looks.jsonl")):
    for look in map(json.loads, open(path)):
        for name, f in look.get("figures", {}).items():
            if f.get("target") != "pace-report" or f.get("stands") not in ("missed", "damage"):
                continue
            figure = re.search(r"([a-z0-9-]+) \(\[0-9", f["figure"])[1]
            row = [r for r in rows if r["utc"] <= look["utc"]][-1]
            of = [t.get("figures", {}).get(figure) for t in row["tasks"]]
            of = [x or 0 for x in of if x is not None or not only.search(figure)]
            line = f.get("above", f.get("below"))
            if figure not in row["totals"] or len(of) < 2:
                print(look["task"], look["look"], name, figure, f["value"], "line", line, "no mean of tasks")
                continue
            mean = sum(of) / len(of)
            error = (sum((x - mean) ** 2 for x in of) / (len(of) - 1) / len(of)) ** 0.5
            near = abs(f["value"] - line) <= 2 * error
            print(look["task"], look["look"], name, figure, f["value"], f"mean {mean:.1f} ± {error:.2f} of {len(of)}", "line", line, "chance" if near else "a miss")
