# What run.py's lines say: for each command on each kind of core, its processor seconds in the slowest and the fastest third of the runs by
# the core's speed, and how far each of three figures scatters over all the runs (its 90th percentile over its 10th): the processor
# seconds, those times the core's speed, those times the mean speed of all the cores. `follows`: the slope of log seconds on log
# speed, 1 where the seconds are the speed's alone.
#   read.py <the lines' file>
import json, math, statistics as st, sys

rows = [json.loads(l) for l in open(sys.argv[1])]
print("core        | command | runs | slowest third: GHz, cpu s | fastest third: GHz, cpu s | scatter: cpu s | x core GHz | x machine GHz | follows")
for key in dict.fromkeys((r["core"], r["kind"]) for r in rows):
    mine = sorted((r for r in rows if (r["core"], r["kind"]) == key), key=lambda r: r["core_ghz"])
    n = len(mine)
    third = max(1, n // 3)

    def scatter(f):
        v = sorted(map(f, mine))
        return v[math.ceil(0.9 * n) - 1] / v[math.ceil(0.1 * n) - 1]

    ends = [f"{st.median(r['core_ghz'] for r in part):.2f}, {st.median(r['cpu_s'] for r in part):.2f}" for part in (mine[:third], mine[-third:])]
    x, y = ([math.log(r[k]) for r in mine] for k in ("core_ghz", "cpu_s"))
    slope = -st.linear_regression(x, y).slope
    print(f"{key[0]:<11} | {key[1]:<7} | {n} | {ends[0]} | {ends[1]} | {scatter(lambda r: r['cpu_s']):.2f} | "
          f"{scatter(lambda r: r['cpu_s'] * r['core_ghz']):.2f} | {scatter(lambda r: r['cpu_s'] * r['machine_ghz']):.2f} | {slope:.2f}")
