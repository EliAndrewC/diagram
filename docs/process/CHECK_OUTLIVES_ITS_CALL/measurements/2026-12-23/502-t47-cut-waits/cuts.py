"""How the builders' slow checks ended their calls, and what the next ask of a cut one found. Reads calls.py's rows.

    python3 cuts.py <calls.jsonl>
"""
import collections, json, re, statistics, sys
GOES = re.compile(r"last-run: this call was stopped, (its check|the hand-in) goes on[^\n]*?(?:kill -- -(\d+))?(?:\n|$)")
WAIT = re.compile(r"waiting on [^\n]*?,? (\d+) s so far")
NAMED = re.compile(r"\bmake\b(?: -\S+)* (?:\S+=(?:\"[^\"]*\"|'[^']*'|\S*) )*(builder-checks|crate-checks|rust-test|builder-done|decide|plan-delta|process-refs)\b[^|;&>\n]*")
rows = []
for line in open(sys.argv[1]):
    r = json.loads(line)
    tree = re.search(r"/diagram/\.worktrees/((?:b|light)\d+)\b", (r["cwd"] or "") if re.search(r"/((b|light)\d+)$", r["cwd"] or "") else r["cmd"])
    m = NAMED.search(r["cmd"])
    if tree and m and not r["cmd"].lstrip().startswith(("grep", "sed", "cat")):
        r["tree"], r["words"] = tree.group(1), m.group(0).strip()
        g = list(GOES.finditer(r["text"]))
        r["cut"] = bool(g)
        r["pid"] = g[-1].group(2) if g else None
        # what stood last above the cut line: a wait line, or work
        before = r["text"][:g[-1].start()].rstrip().split("\n")[-1] if g else ""
        w = WAIT.search(before)
        r["wait"] = int(w.group(1)) if w else None
        r["bare"] = not g and re.search(r"Terminated|exit(?: code)? (?:124|143)\b", r["text"]) is not None and r["s"] >= 60
        rows.append(r)
print("calls in pool trees:", len(rows), " sessions:", len({r['path'] for r in rows}))
by = collections.defaultdict(list)
for r in rows: by[r["goal"]].append(r)
print("goal | calls | 160 s or more | cut, run goes on | cut waiting | cut, no word of a run going on")
for g, x in sorted(by.items(), key=lambda i: -len(i[1])):
    print(g, "|", len(x), "|", sum(r["s"] >= 160 for r in x), "|", sum(r["cut"] for r in x), "|", sum(r["wait"] is not None for r in x), "|", sum(r["bare"] for r in x))
# each cut call and the next ask of the same goal in the same session
nxt = collections.Counter(); restarts = []; s = collections.defaultdict(list)
for r in rows: s[r["path"], r["goal"]].append(r)
runs = {}
for k, x in s.items():
    for a, b in zip(x, x[1:] + [None]):
        if not a["cut"]: continue
        if a["pid"]: runs.setdefault((a["tree"], a["pid"]), []).append(a)
        if b is None: nxt["never asked again"] += 1; continue
        same = "same words" if a["words"] == b["words"] else "other words"
        if not b["cut"]: nxt[same, "next call read an end"] += 1
        elif not a["pid"] or not b["pid"]: nxt[same, "cut again, pid not shown"] += 1
        elif a["pid"] == b["pid"]: nxt[same, "cut again, the SAME run"] += 1
        else: nxt[same, "cut again, ANOTHER run"] += 1; restarts.append((a, b, same))
print("\nafter a cut:"); [print(" ", k, n) for k, n in nxt.most_common()]
n = [len(v) for v in runs.values()]
print("runs with a pid shown:", len(n), " cut calls each:", sorted(collections.Counter(n).items()))
grow = [(max(r["wait"] for r in v if r["wait"] is not None), k) for k, v in runs.items() if any(r["wait"] is not None for r in v)]
print("longest single wait seen in a run, over 170 s (only a run that kept its wait can say so):", sum(g[0] > 170 for g in grow), "of", len(grow), "; top", sorted(grow, reverse=True)[:5])
json.dump([(a["t0"], a["tree"], a["path"], a["pid"], a["wait"], a["words"], b["t0"], b["pid"], b["words"], same) for a, b, same in restarts], open("restarts.json", "w"), indent=0)
json.dump([(r["t0"], r["tree"], r["path"], r["s"], r["goal"], r["cmd"][:300], r["text"][-300:]) for r in rows if r["bare"]], open("bare.json", "w"), indent=0)
# the cuts that stood in a wait alone, by what the next ask found
w = collections.Counter()
for k, x in s.items():
    for a, b in zip(x, x[1:] + [None]):
        if a["cut"] and a["wait"] is not None:
            w["never asked again" if b is None else "another command's words" if a["words"] != b["words"] else "read an end" if not b["cut"] else "pid not shown" if not (a["pid"] and b["pid"]) else "the SAME run" if a["pid"] == b["pid"] else "ANOTHER run"] += 1
print("\ncut while waiting, the next ask found:", w.most_common())
