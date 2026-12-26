# 497 T42: every taking of origin/main into staging in the lane's log, what stopped it, how long validation stood, what its repair
# cost, and a replay of each stopped one under the other orders. Read-only on the repository: merge-tree's objects go to SCRATCH.
#   python3 -I replay.py <tree> <scratch dir> <until, ISO UTC> > replay.out     (stopped.jsonl beside this file)
import bisect, collections, datetime, json, os, re, statistics, subprocess, sys
tree, scratch, until = sys.argv[1:4]
here = os.path.dirname(os.path.abspath(__file__))
def plain(*a): return subprocess.run(["git", "-C", tree, *a], capture_output=True, text=True)
common = plain("rev-parse", "--path-format=absolute", "--git-common-dir").stdout.strip()
os.makedirs(scratch + "/objects", exist_ok=True)
env = dict(os.environ, GIT_OBJECT_DIRECTORY=scratch + "/objects", GIT_ALTERNATE_OBJECT_DIRECTORIES=common + "/objects",
           GIT_AUTHOR_NAME="t", GIT_AUTHOR_EMAIL="t", GIT_COMMITTER_NAME="t", GIT_COMMITTER_EMAIL="t")
def git(*a): return subprocess.run(["git", "-C", tree, *a], capture_output=True, text=True, env=env)
def sec(s): return datetime.datetime.fromisoformat(s.replace("Z", "+00:00")).timestamp()
def load(p): return [json.loads(l) for l in open(p) if l.strip().startswith("{")]
T = sec(until)
log = [r for r in load(common + "/l7r-lane/lane.jsonl") if sec(r["utc"]) <= T]
reps = [r for r in load(common + "/l7r-lane/repairs.jsonl") if sec(r["utc"]) <= T]
usage = load(common + "/l7r-events/usage/usage.jsonl")
attempt = {r["repair"]: r.get("attempt", "") for r in reps}
chain = [l.split() for l in plain("log", "--first-parent", "--reverse", "--format=%H %ct", "staging").stdout.splitlines()]
times = [int(c[1]) for c in chain]
for i in range(1, len(times)): times[i] = max(times[i], times[i - 1])
def tip(t): return chain[max(0, bisect.bisect_right(times, t) - 1)][0]
def holds(m, c): return plain("merge-base", "--is-ancestor", m, c).returncode == 0
def held_at(m):  # when staging first held m
    lo, hi = 0, len(chain)
    while lo < hi:
        mid = (lo + hi) // 2
        if holds(m, chain[mid][0]): hi = mid
        else: lo = mid + 1
    return times[lo] if lo < len(chain) else None
def merge(ours, theirs, base=None):  # (the result's tree, the paths git stops on)
    r = git("merge-tree", "--write-tree", "--name-only", "--no-messages", *(["--merge-base=" + base] if base else []), ours, theirs)
    out = r.stdout.splitlines()
    if r.returncode > 1: return None, None
    return out[0], sorted({l for l in out[1:] if l})
def kind(p):
    if p.startswith(("git ", "rust-")): return "other"
    if p.startswith("rust/") and p.endswith(".rs"): return "test code" if "test" in p else "code"
    if p.startswith(("specs/", "docs/", "dev/")): return "record or docs"
    return "config or other"
def cost(rid):
    ls = [u for u in usage if u.get("feature") == "main" and rid in u.get("tasks", [])]
    whole = [u for u in ls if not u.get("after")]
    if not whole: return None
    ls = [whole[-1]] + [u for u in ls if u.get("after") and ls.index(u) > ls.index(whole[-1])]
    tok = [u["tokens"] for u in ls if isinstance(u.get("tokens"), dict)]
    mins = sum(p.get("minutes") or 0 for u in ls for p in u.get("parts", []) if isinstance(p, dict) and p.get("agent") != "plan review")
    return {"minutes": round(mins, 1), "total": sum(t["total"] for t in tok), "output": sum(t["output"] for t in tok)}
batches = [(sec(r["utc"]), r) for r in log if r["event"] == "batch"]
pushes = [r for r in log if r["event"] == "push" and r.get("code") == 0]
fixed = collections.defaultdict(list)
for r in log:
    if r["event"] == "fixed" and r.get("code") == 0: fixed[r["batch"]].append(r)
rows = []
for r in (x for x in log if x["event"] == "take-main"):
    t, m = sec(r["utc"]), r["main"]
    row = {"utc": r["utc"], "main": m[:10], "conflict": r.get("conflict", []), "repair": r.get("repair")}
    nxt = next((b for b in batches if b[0] > t), None)
    row["next_batch_min"] = round((nxt[0] - t) / 60, 1) if nxt else None
    row["next_batch_changes"] = len(nxt[1].get("changes", [])) if nxt else None
    h = held_at(m); row["held_min"] = round(max(0, h - t) / 60, 1) if h else None
    # the batch this main came from: the last pushed before the taking, its fix-up where main holds one
    b = next((p["batch"] for p in reversed(pushes) if sec(p["utc"]) <= t + 5), None)
    fx = [f for f in fixed.get(b, []) if holds(f["commit"], m)]
    row.update(batch=b, fixes=len(fixed.get(b, [])), from_fix=bool(fx))
    if row["conflict"]:
        row["kinds"] = sorted({kind(re.split(r" \(", c)[0]) for c in r["conflict"]}); row["cost"] = cost(r["repair"])
        stops = {re.split(r" \(", c)[0] for c in r["conflict"]}
        s = re.search(r"into staging ([0-9a-f]+)", attempt.get(r["repair"], "")); s = s and s[1]
        row["staging"] = s
        if s:
            base = plain("merge-base", s, m).stdout.strip()
            row["main_side"] = plain("log", "--no-merges", "--format=%s", base + ".." + m, "--", *stops).stdout.splitlines()
            row["control_stops"] = sorted(stops & set(merge(s, m)[1] or []))  # the control: does git itself stop there
            subj = row["main_side"]
            row["writers"] = sorted({"tick" if re.search(r"ticked|untick", x) else "eject" if x.startswith("eject") else "fix-up" if re.search(r"fix-up|repair r|fix-up r|lint", x) else "other" for x in subj})
            row["lint"] = any(re.search(r"lint|clippy", x) for x in subj)
            d = next((x for x in log if x["event"] == "move" and x.get("move") == "dispatch" and x.get("repair") == r["repair"]), None)
            row["dispatch_min"] = round((sec(d["utc"]) - t) / 60, 1) if d else None
        if fx:
            f = fx[-1]; tf, F = sec(f["utc"]), f["commit"]
            row["fix_to_take_min"] = round((t - tf) / 60, 1); S = tip(tf)
            _, p = merge(S, F); row["merge_at_fix_stops"] = None if p is None else sorted(stops & set(p))
            # what main gained after the fix (an eject, a tick) and the taking would still stop on, the fix merged already
            row["main_after_fix_stops"] = late = sorted(stops & set(plain("diff", "--name-only", F, m).stdout.split()))
            # the hold left had the same repair begun at the fix's commit: whole where main's later commits stop it again, none
            # where the merge at the fix would not stop
            if row["held_min"] is not None and p is not None:
                row["order_b"] = "stops again" if late else "resolved at the fix" if stops & set(p) else "no conflict left"
                row["held_if_at_fix"] = row["held_min"] if late else round(max(0, row["held_min"] - row["fix_to_take_min"]), 1) if stops & set(p) else 0
            # the fix alone put on staging: from the batch's head before it
            fu = [x for x in log if x["event"] == "fixup" and x.get("batch") == b and x.get("base")]
            fb = next((x["base"] for x in reversed(fu) if sec(x["utc"]) <= tf), None)
            if fb and holds(fb, F):
                wrote = set(plain("diff", "--name-only", fb, F).stdout.split())
                row["fix_wrote_stops"] = sorted(stops & wrote)
                tr, p = merge(S, F, fb); row["pick_stops"] = None if p is None else sorted(stops & set(p))
                if p == []:
                    c = git("commit-tree", tr, "-p", S, "-m", "pick").stdout.strip()
                    _, q = merge(c, m); row["take_after_pick_stops"] = sorted(stops & set(q or []))
    rows.append(row)
HAND = {  # the fix-up's own hunk at the stopped paths, read by hand (git diff -U0 of its base and its commit)
    "lint rewrite": "r170 r204 r213 r302 r303 r308 r390 r392 r436 r459 r463 r511 r528 r532 r597 r615 r635 r637 r653",
    "coverage test added": "r235 r238 r265 r271 r305 r313 r350 r517 r518",
    "comment, record, config or removal": "r257 r320 r337 r340 r344 r348 r358 r420 r560 r643"}
hand = {i: k for k, v in HAND.items() for i in v.split()}
for r in rows:
    if r["conflict"]: r["hand"] = hand.get(r["repair"], "not the fix-up's: a tick, an eject or a change on main" )
with open(here + "/stopped.jsonl", "w") as out:  # one line a stopped taking, every field
    for r in rows:
        if r["conflict"]: out.write(json.dumps(r) + "\n")
def med(x): x = [v for v in x if v is not None]; return f"n {len(x)}, median {statistics.median(x):.1f}, mean {statistics.mean(x):.1f}, max {max(x):.1f}, sum {sum(x):.0f}" if x else "none"
def show(name, rs):
    c = [r for r in rs if r["conflict"]]; k = [r for r in rs if not r["conflict"]]
    print(f"\n## {name}: {len(rs)} takings, {len(c)} stopped ({100*len(c)/max(1,len(rs)):.1f}%)")
    for a, g in (("from a fix-up", True), ("no fix-up", False)):
        x = [r for r in rs if r["from_fix"] == g]; print(f"  {a}: {len(x)} takings, {sum(bool(r['conflict']) for r in x)} stopped")
    print("  stopped, by what wrote the hunk on main (by hand):", dict(collections.Counter(r["hand"] for r in c)))
    print("  stopped, by kinds of path:", dict(collections.Counter(" + ".join(r["kinds"]) for r in c)))
    print("  minutes until staging held main - stopped:", med([r["held_min"] for r in c]))
    print("  minutes until the next batch formed - stopped:", med([r["next_batch_min"] for r in c]))
    print("  minutes until the next batch formed - clean:  ", med([r["next_batch_min"] for r in k]))
    print("  changes in the next batch - stopped:", med([r["next_batch_changes"] for r in c]))
    print("  changes in the next batch - clean:  ", med([r["next_batch_changes"] for r in k]))
    u = [r["cost"] for r in c if r["cost"]]
    print("  repair agent minutes:", med([x["minutes"] for x in u])); print("  repair tokens, M:", med([x["total"]/1e6 for x in u])); print("  repair output tokens, k:", med([x["output"]/1e3 for x in u]))
    f = [r for r in c if r["from_fix"]]
    print("  fix committed to main tried, minutes:", med([r.get("fix_to_take_min") for r in f]))
    for key in ("control_stops", "merge_at_fix_stops", "fix_wrote_stops", "pick_stops", "take_after_pick_stops"):
        v = [r[key] for r in f if r.get(key) is not None]; print(f"  {key}: {sum(bool(x) for x in v)} of {len(v)}")
    print("  merged into staging at the fix:", dict(collections.Counter(r.get("order_b") for r in f)))
    pk = [r for r in f if r.get("pick_stops") is not None]
    print("  the fix put on staging first:", dict(collections.Counter("the pick stops" if r["pick_stops"] else "not replayed (the pick stops on another path)" if "take_after_pick_stops" not in r else "the pick is clean, the taking still stops" if r["take_after_pick_stops"] else "spared" for r in pk)))
    g = [r for r in f if r.get("control_stops") and r.get("merge_at_fix_stops") is not None]
    print(f"  of the {len(g)} the control reproduces: merged at the fix stops {sum(bool(r['merge_at_fix_stops']) for r in g)}; picked at the fix stops {sum(bool(r.get('pick_stops')) for r in g)}")
    print("  held today, those cases:", med([r["held_min"] for r in f if "held_if_at_fix" in r])); print("  held if begun at the fix:", med([r["held_if_at_fix"] for r in f if "held_if_at_fix" in r]))
    print("  minutes from the stop to the repair's dispatch:", med([r.get("dispatch_min") for r in c]))
    print("  writers on main of the stopped paths:", dict(collections.Counter(" + ".join(r.get("writers", [])) for r in c)), "; a commit naming lint or clippy:", sum(bool(r.get("lint")) for r in c))
show("all", rows)
show("since 2026-12-13", [r for r in rows if r["utc"] >= "2026-12-13"])
show("since 2026-12-17", [r for r in rows if r["utc"] >= "2026-12-17"])
show("the last 30", rows[-30:])
ids = {r["batch"] for r in log if r["event"] == "push" and r.get("code") == 0}
print("\npushed batches", len(ids), "with a fix-up", sum(i in fixed for i in ids), "with two or more", sum(len(fixed[i]) > 1 for i in ids if i in fixed))
for name, frm in (("all", ""), ("since 2026-12-13", "2026-12-13"), ("since 2026-12-17", "2026-12-17")):
    n = red = ej = landed = again = 0
    for i, fs in fixed.items():
        if fs[0]["utc"] < frm: continue
        n += 1; t0 = sec(fs[0]["utc"]); mine = [x for x in log if x.get("batch") == i and sec(x["utc"]) > t0]
        runs = [x for x in mine if x["event"] == "run"]
        red += any(x.get("code") not in (0, None) for x in runs); ej += any(x["event"] == "eject" for x in mine)
        again += any(x["event"] == "fixup" and x.get("n", 1) > 1 for x in mine); landed += any(x["event"] == "landed" for x in mine)
    nb = [r for r in log if r["event"] == "batch" and r["utc"] >= frm]
    print(f"{name}: batches formed {len(nb)}, with a fix committed {n}; after that fix: a red run in {red}, an ejection in {ej}, another fix-up asked in {again}, landed {landed}")
oth = [r for r in reps if r["kind"] == "integrate" and r.get("why") == "main" and not r.get("attempt", "").startswith("git merge")]
print("integrate repairs, why main:", sum(r["kind"] == "integrate" and r.get("why") == "main" for r in reps), "- not a stopped merge:", len(oth))
for r in oth: print("  ", r["utc"], r["repair"], "|".join(r["units"])[:110], "|", r["attempt"][-60:])
print("\n## stopped takings")
for r in rows:
    if r["conflict"]: print(r["utc"], r["main"], r["repair"], r["batch"], "fix" if r["from_fix"] else "-", "held", r["held_min"], "next", r["next_batch_min"], r["next_batch_changes"], "|", "+".join(r["kinds"]), "| at-fix", r.get("merge_at_fix_stops"), "pick", r.get("pick_stops"), "|", " ; ".join(x[:70] for x in r.get("main_side", [])[:3]))
