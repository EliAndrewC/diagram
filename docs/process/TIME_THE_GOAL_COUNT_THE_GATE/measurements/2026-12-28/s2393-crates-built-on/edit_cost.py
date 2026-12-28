#!/usr/bin/env python3
# What the edits of each crate made others compile (S2393): every compile of the event logs whose reason is "dep <crate>", followed within
# its own build down to the crates that were changed themselves, and its seconds shared equally among those. Nothing is compiled or written.
#   python3 edit_cost.py <event log dir> <tree> <since UTC> <until UTC>
import collections, glob, json, subprocess, sys
logs, tree, since, until = sys.argv[1:5]
why, lost, total, users = collections.Counter(), 0.0, 0.0, collections.defaultdict(set)
cost, own = collections.Counter(), collections.Counter()
for f in glob.glob(logs + "/*.jsonl"):
    for line in open(f, errors="replace"):
        if '"step":"build"' not in line or '"units"' not in line: continue
        try: l = json.loads(line)
        except ValueError: continue
        if not (since <= l.get("t0", "") < until): continue
        got = collections.defaultdict(set)
        for u in l["units"]:
            got[u["crate"]].add(u.get("why") or "")
        def roots(w, seen):
            if not w.startswith("dep "): return {None}
            c = w[4:].split()[0].rstrip(",")
            if c in seen: return set()
            if c not in got: return {c}   # made or served in a run before: changed under this one all the same
            out = set()
            for x in got[c]: out |= roots(x, seen | {c}) if x.startswith("dep ") else {c}
            return out
        for u in l["units"]:
            s = u.get("secs") or 0
            if u.get("served") or not s: continue
            total += s; w = u.get("why") or ""; why[w.split(" ")[0]] += s
            if not w.startswith("dep "): own[u["crate"]] += s; continue
            r = roots(w, {u["crate"]}) - {None}
            if not r: lost += s
            for c in r: cost[c] += s / len(r); users[c].add((l["clone"], l.get("task")))
dirs = {}
for m in subprocess.run(["git", "-C", tree, "ls-files", "rust/**/Cargo.toml"], capture_output=True, text=True).stdout.split():
    for x in open(f"{tree}/{m}"):
        if x.startswith("name"): dirs[x.split('"')[1]] = m[:-10]; break
print(f"{since} to {until}: {total/60:.0f} compile minutes, by reason", {k: round(v / 60) for k, v in why.most_common(8)}, f"unfollowed {lost/60:.0f}")
print("crate changed | minutes others compiled for it | tasks and trees | landings that changed it | minutes a landing")
for c, s in cost.most_common(25):
    d = dirs.get(c); n = 0
    if d:
        n = len(subprocess.run(["git", "-C", tree, "log", "--no-merges", "--since", since, "--until", until, "--format=%h", "--", d + "src", d + "Cargo.toml"], capture_output=True, text=True).stdout.split())
    print(f"{c} | {s/60:.1f} | {len(users[c])} | {n} | {s/60/n if n else 0:.1f}")
