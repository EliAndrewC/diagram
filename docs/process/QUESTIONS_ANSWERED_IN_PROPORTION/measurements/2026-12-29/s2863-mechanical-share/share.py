# What feature 532's tasks marked mechanical (marks.tsv) spent of all it spent, from the usage log.
#   python3 -I share.py [<usage.jsonl>]
# A task's last whole line holds all its builders and reviews up to its hand-in; its last `after` line, if later, what came after.
import json
import pathlib
import re
import sys

LOG = sys.argv[1] if len(sys.argv) > 1 else "/diagram/.git/l7r-events/usage/usage.jsonl"
# dollars a million tokens: fresh, cache write (5 minutes), cache read, output, as rust/gate/crates/measure_usage's report.rs has them
PRICE = {"claude-opus-5-6": (4.0, 5.0, 0.2, 20.0), "claude-sonnet-5-6": (2.0, 2.5, 0.1, 10.0)}
KEYS = ("fresh", "cache_write", "cache_read", "output")


def price(part, as_model=None):
    each = PRICE[as_model or part["model"]]
    return sum(part["tokens"][k] * p for k, p in zip(KEYS, each)) / 1e6


marks = {}
for line in (pathlib.Path(__file__).parent / "marks.tsv").read_text().splitlines()[1:]:
    task, mark, _ = line.split("\t")
    marks[task] = mark

last = {}
for line in open(LOG):
    row = json.loads(line)
    if not row.get("parts"):
        continue
    for task in row.get("tasks", []):
        own = row["feature"] == "532" and re.fullmatch(r"T(09|[1-9]\d)", task)
        beside = row["feature"] == "standalone" and re.fullmatch(r"S28(3[3-9]|4[0-4])", task)
        if own or beside:
            assert len(row["tasks"]) == 1, row["tasks"]
            last.setdefault(task, {})["after" if row.get("after") else "whole"] = row

sums = {}
for task, rows in last.items():
    whole, after = rows["whole"], rows.get("after")
    parts = whole["parts"] + (after["parts"] if after and after["utc"] >= whole["utc"] else [])
    group = sums.setdefault(marks.get(task, "opus"), [0, 0, 0.0, 0.0, 0.0])
    group[0] += 1
    for p in parts:
        group[1] += p["tokens"]["total"]
        group[2] += price(p)
        if p["type"] == "builder":
            group[3] += price(p)
            group[4] += price(p, "claude-sonnet-5-6")
total = [sum(g[i] for g in sums.values()) for i in range(5)]
print("mark\ttasks\ttokens M\tprice $\tshare of price\tits builders $\tthe same tokens on Sonnet $")
for name, g in [*sorted(sums.items()), ("all", total)]:
    print(f"{name}\t{g[0]}\t{g[1] / 1e6:.0f}\t{g[2]:.1f}\t{100 * g[2] / total[2]:.1f}%\t{g[3]:.1f}\t{g[4]:.1f}")
print("no line in the log:", " ".join(t for t in marks if t not in last) or "none")
print("in the log and not in marks.tsv:", " ".join(t for t in last if t not in marks) or "none")
