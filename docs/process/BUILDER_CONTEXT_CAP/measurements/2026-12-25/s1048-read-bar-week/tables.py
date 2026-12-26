#!/usr/bin/env python3
# S1048: the tables of what followed each refused read, from follow.py's chains.jsonl. Usage: python3 -I tables.py chains.jsonl
import collections, json, statistics as st, sys

BPT = 2.27  # bytes a token over the window's read results, from sessions.jsonl
FILE_BAR, CALL_BAR = "2026-12-21T00:01", "2026-12-22T22:00"
RULES = "/scripts/container/builder/"
C = [json.loads(l) for l in open(sys.argv[1])]
zero = [c for c in C if not c["replaced"] or c["form"] != "allowed" and not c["files"]]
C = [c for c in C if c not in zero]
print(f"left out, no size or no file read from the refusal: {len(zero)}\n")
refused = [c for c in C if c["form"] == "call"]
rules = [c for c in refused if any(RULES in f for f in c["files"])]
work = [c for c in refused if c not in rules]
ok = [c for c in work if c["ok"]]
allowed = [c for c in C if c["form"] == "allowed" and c["model"] == "claude-opus-5-6"]
before = [c for c in allowed if FILE_BAR <= c["ts"] < CALL_BAR]


def row(title, S, back="part"):
    if not S:
        return
    n, rep, got = len(S), sum(c["replaced"] for c in S), sum(c[back] for c in S)
    extra = sum(c.get("message", 0) + c.get("retyped", 0) for c in S)
    print(f"| {title} | {n} | {rep / BPT / n:,.0f} | {got / BPT / n:,.0f} | {got / rep:.0%} | {st.median(c[back] / c['replaced'] for c in S):.0%} "
          f"| {sum(c[back] > c['replaced'] for c in S) / n:.0%} | {extra / BPT / n:,.0f} |")


print("| reads | n | tokens the read held, mean | read of the same files in the next 5 calls, mean | together | median | more than the read | message and commands, tokens, mean |\n|---|---:|---:|---:|---:|---:|---:|---:|")
row("refused under the bar on each file", [c for c in C if c["form"] == "file"])
row("refused under the bar on a call's reads, all", refused)
row("the same, whole results counted (upper bound)", refused, "back")
row("of them the builder rules' files", rules)
row("of them any other file", work)
row("any other file, WHOLE_READ_OK then given", ok)
row("any other file, read by parts", [c for c in work if not c["ok"]])
row("control: a read over 8.2 kB let through, 12-21 00:01Z to 12-22 22:00Z", before)
print(f"\nrefusals {sum(c['refusals'] for c in refused)}; chains {len(refused)} in {len({c['file'] for c in refused})} sessions; nothing read back "
      f"{sum(c['part'] == 0 for c in refused)}; in two calls or more {sum(c['calls'] > 1 for c in refused)}; WHOLE_READ_OK given {sum(c['ok'] > 0 for c in refused)}")
over = collections.Counter()
for c in work:
    a = c["asked"]
    over["to 10 kB" if a <= 10_000 else "to 12 kB" if a <= 12_000 else "to 16 kB" if a <= 16_000 else "to 24 kB" if a <= 24_000 else "over 24 kB"] += 1
print("bytes the refused call asked, other files:", dict(over))
for lo, hi in ((8000, 10000), (10000, 12000), (12000, 16000), (16000, 24000), (24000, 10**9)):
    row(f"any other file, asked {lo:,} to {hi:,}" if hi < 10**9 else "any other file, asked over 24,000", [c for c in work if lo < c["asked"] <= hi])
name = collections.Counter("/".join(f.split("/")[4:]) for c in refused for f in c["files"])
print("\nmost refused:", "; ".join(f"{k} {v}" for k, v in name.most_common(8)))
