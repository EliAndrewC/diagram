# T126: what the lane's log and the pool's log hold today of the counts US7 names (read-only).
import collections, json, statistics, sys
common = sys.argv[1]
def lines(p):
    return [json.loads(x) for x in open(p) if x.strip()]
L = lines(common + "/l7r-lane/lane.jsonl")
P = lines(common + "/builder-pool.log")
print("lane log:", L[0]["utc"], "to", L[-1]["utc"])
print("events:", dict(collections.Counter(l["event"] for l in L)))
print("eject why:", dict(collections.Counter(l.get("why") for l in L if l["event"] == "eject")))
runs = [l for l in L if l["event"] == "run"]
green = sorted(l["minutes"] for l in runs if l["code"] == 0)
print("runs:", len(runs), "green:", len(green), "green minutes:", green, "median:", statistics.median(green))
b = [len(l["changes"]) for l in L if l["event"] == "batch"]
print("batches:", len(b), "changes:", sum(b), "mean:", round(sum(b) / len(b), 2), "largest:", max(b))
print("pool events:", dict(collections.Counter(p.get("event") for p in P)))
d = [p for p in P if p.get("event") == "done" and p.get("handed_in")]
print("hand-ins:", len(d), d[0]["utc"], "to", d[-1]["utc"])
