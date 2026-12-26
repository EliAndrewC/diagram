# 501 T90: the build seconds the event log holds for each of the four crates: `build` Phase lines of one crate alone, by crates compiled
# (0: nothing to do; 1: the crate itself; more: crates below it too). l7r_guard_session is counted since it exists, 2026-12-19.
# usage: builds.py <git common dir> <since, UTC ISO> <until, UTC ISO>
import collections, datetime, glob, json, sys
at = lambda s: datetime.datetime.fromisoformat(s.replace("Z", "+00:00")).timestamp()
G, S, U = sys.argv[1], at(sys.argv[2]), at(sys.argv[3])
d = collections.defaultdict(list)
for f in glob.glob(G + "/l7r-events/*.jsonl"):
    for l in open(f):
        if '"Phase"' not in l or '"build"' not in l: continue
        try: e = json.loads(l)
        except ValueError: continue
        c = e.get("crates") or []
        if e.get("step") == "build" and len(c) == 1 and S <= at(e["t0"]) < U: d[c[0]].append((at(e["t0"]), at(e["t1"]) - at(e["t0"]), e.get("compiled") or 0))
for c in ("rust/gate/crates/rustc", "rust/gate/crates/reviews", "rust/guard/session", "rust/gate/crates/plan"):
    days = (U - max(S, min(t for t, _, _ in d[c]))) / 86400
    for name, ok in (("0", lambda n: n == 0), ("1", lambda n: n == 1), ("2+", lambda n: n > 1)):
        v = sorted(s for _, s, n in d[c] if ok(n))
        print(f"{c}: {days:.1f} days, {name} compiled: {len(v)} builds, median {v[len(v)//2]:.1f} s, 90th {v[int(len(v)*.9)]:.1f} s, sum {sum(v):.0f} s, {sum(v)/days:.0f} s a day")
