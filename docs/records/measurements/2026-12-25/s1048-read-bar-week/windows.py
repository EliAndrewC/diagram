#!/usr/bin/env python3
# S1048: the share of builder sessions past the context cap, by the read bar in force when each started, from sessions.jsonl of
# 501 T80's measure.py. Usage: python3 -I windows.py sessions.jsonl
import collections, json, statistics as st, sys

FILE_BAR, CALL_BAR = "2026-12-21T00:01", "2026-12-22T22:00"  # each bar's first refusal in a transcript
CAP = 300_000
READS = ("whole-file read", "part read", "saved output re-read", "search", "git", "shell other")
R = [json.loads(l) for l in open(sys.argv[1])]
med = lambda xs: st.median(xs) if xs else 0


def bar(s):
    return "none" if s["start"] < FILE_BAR else "each file" if s["start"] < CALL_BAR else "a call's reads"


def row(title, S):
    if not S:
        return
    n, c = len(S), sum(s["peak"] > CAP for s in S)
    rd = [sum(v for k, v in s["kinds"].items() if k in READS) for s in S]
    big = [sum(r["tokens"] for r in s["results"] if r["kind"] in READS and r["bytes"] > 8200) for s in S]
    stop = sum(s["peak"] > CAP and not s["handed"] for s in S)
    print(f"| {title} | {n} | {c} ({c / n:.1%}) | {stop} | {med([s['peak'] for s in S]):,.0f} | {sum(rd) / n:,.0f} | {sum(big) / n:,.0f} "
          f"| {med([s['calls'] for s in S])} | {sum(sum(s['ctxs']) for s in S) / n / 1e6:.2f} |")


HEAD = "| sessions | n | past the cap | of them not handed in | peak, median | read tokens a session | in results over 8.2 kB | calls, median | M tokens spent a session |\n|---|---:|---:|---:|---:|---:|---:|---:|---:|"
is491 = lambda s: s["task"].startswith("491") and s["kind"] == "fix"
light = lambda s: "light" in s["file"].split("/")[0]
for title, keep in (("every session", lambda s: True), ("opus-5-6 alone", lambda s: s["model"] == "claude-opus-5-6"),
                    ("opus-5-6, 491's fixes apart", lambda s: s["model"] == "claude-opus-5-6" and not is491(s)),
                    ("opus-5-6, 491's fixes apart, Rust trees", lambda s: s["model"] == "claude-opus-5-6" and not is491(s) and not light(s)),
                    ("opus-5-6, 491's fixes apart, light trees", lambda s: s["model"] == "claude-opus-5-6" and not is491(s) and light(s)),
                    ("opus-5-6, 491's fixes apart, kind fix, Rust trees", lambda s: s["model"] == "claude-opus-5-6" and not is491(s) and not light(s) and s["kind"] == "fix")):
    print(f"\n## {title}\n\n{HEAD}")
    S = [s for s in R if keep(s)]
    for b in ("none", "each file", "a call's reads"):
        row(b, [s for s in S if bar(s) == b])
print(f"\n## opus-5-6, 491's fixes apart, by start day\n\n{HEAD}")
D = collections.defaultdict(list)
for s in R:
    if s["model"] == "claude-opus-5-6" and not is491(s):
        D[s["start"][:10] + ", " + bar(s) + (", light" if light(s) else ", Rust")].append(s)
for k in sorted(D):
    row(k, D[k])
