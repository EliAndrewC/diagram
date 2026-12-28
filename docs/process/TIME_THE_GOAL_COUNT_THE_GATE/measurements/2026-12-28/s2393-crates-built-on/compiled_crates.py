#!/usr/bin/env python3
# The crates a finished task's builds compiled, those the shared cache served left out: `compiled-crates` of `make pace`, told before that
# figure stood (S2393). A task is finished at the commit on staging or develop whose subject opens with its id; its builds are all of the logs'.
#   python3 compiled_crates.py <event log dir> <tree> <from UTC> <to UTC>...
import collections, glob, json, re, subprocess, sys
logs, tree, *hours = sys.argv[1:]
n, built = collections.Counter(), set()
for f in glob.glob(logs + "/standalone*.jsonl"):
    for line in open(f, errors="replace"):
        if '"step":"build"' not in line or '"units"' not in line: continue
        try: l = json.loads(line)
        except ValueError: continue
        c = sum(1 for u in l["units"] if (u.get("secs") or 0) > 0 and not u.get("served"))
        n[l.get("task")] += c
        built.add(l.get("task"))
for a, b in zip(hours[::2], hours[1::2]):
    said = subprocess.run(["git", "-C", tree, "log", "staging", "develop", "--no-merges", "--since", a, "--until", b, "--format=%s"], capture_output=True, text=True).stdout
    done = set(re.findall(r"^(S\d+):", said, re.M))
    had = done & built
    print(f"{a} to {b}: {len(done)} standalone tasks finished, {sum(n[t] for t in done) / max(len(done), 1):.1f} crates compiled a task; {len(had)} that built, {sum(n[t] for t in had) / max(len(had), 1):.1f} each")
