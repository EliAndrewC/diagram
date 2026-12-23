#!/usr/bin/env python3
# 501 T80: the tables of results.md, from measure.py's sessions.jsonl.
# Usage: python3 -I analyze.py sessions.jsonl > tables.txt
import collections, json, re, statistics as st, sys
from datetime import datetime

CAP = 300_000
R = [json.loads(l) for l in open(sys.argv[1])]
when = lambda t: datetime.fromisoformat(t.replace("Z", "+00:00")).timestamp()
med = lambda xs: st.median(xs) if xs else 0
READS = ("whole-file read", "part read", "saved output re-read", "search", "git", "shell other")
RNG = re.compile(r"sed -n\s+['\"]?(\d+),(\d+|\$)p")
LINE = 43.3  # bytes a line: the median of 577 calls that were one `sed -n` of one .rs file


def group(k):
    return "make, every target" if k.startswith("make ") else k


def name(s):
    return "lane-648 fix-up" if s["kind"] == "fixup" and s["task"].startswith("491 491:T19") else s["task"][:14]


capped = [s for s in R if s["peak"] > CAP]
stops = [s for s in capped if not s["handed"]]
under = [s for s in R if s["peak"] <= CAP and s["handed"]]
pool, match, other = list(under), [], 0
for s in sorted(capped, key=lambda s: s["start"]):
    same = [u for u in pool if u["kind"] == s["kind"] and u["start"][:10] == s["start"][:10]]
    if not same:
        same, other = pool, other + 1
    u = min(same, key=lambda u: abs(when(u["start"]) - when(s["start"])))
    pool.remove(u)
    match.append(u)


def after(s):
    return min((t for t in R if t["task"] == s["task"] and t["start"] >= s["end"]), key=lambda t: t["start"], default=None)


def remaining(s, seen=0):
    # Tokens the task still needed after this stop: each later session's growth past its first edit, to the hand-in.
    n = after(s)
    if n is None or not n["edit"] or seen > 6:
        return None
    more = 0 if n["handed"] else remaining(n, seen + 1)
    return None if more is None else n["peak"] - n["edit"][2] + more


def ranged(r):
    # A `sed -n a,b p` whose lines alone pass the 8,000-byte bar: the bytes over it, at LINE a line.
    if r["kind"] not in READS:
        return 0
    spans = [(int(b) - int(a) + 1) * LINE if b != "$" else r["bytes"] for a, b in RNG.findall(r["what"])]
    return min(sum(max(0, x - 8000) for x in spans), max(0, r["bytes"] - 8000))


def whole(r):
    return max(0, r["bytes"] - 8000) if "WHOLE_READ_OK" in r["what"] and r["kind"] in READS else 0


def callcap(n):
    return lambda r: max(0, r["bytes"] - n) if r["kind"] in READS else 0


LEVERS = [("a range over 8 kB refused as a whole read is", ranged), ("the same, and WHOLE_READ_OK gone", lambda r: max(ranged(r), whole(r))),
          ("one call's reads return at most 16 kB", callcap(16_000)), ("one call's reads return at most 12 kB", callcap(12_000)),
          ("one call's reads return at most 8 kB", callcap(8_000)),
          ("the rules read at launch half as long", lambda r: r["bytes"] / 2 if "container/builder" in r["what"] else 0)]


def table(title, S):
    T = collections.Counter()
    for s in S:
        for k, v in s["kinds"].items():
            T[group(k)] += v
    n, tot = len(S), sum(T.values())
    if not n:
        print(f"\n### {title}: none")
        return
    e = [s["edit"][2] for s in S if s["edit"]]
    print(f"\n### {title}: {n} sessions\ncontext, median tokens: first turn {med([s['first'] for s in S]):,.0f}; first edit {med(e):,.0f} ({len(e)} edited); "
          f"end {med([s['last'] for s in S]):,.0f}. API calls {med([s['calls'] for s in S])}, results {med([len(s['results']) for s in S])}, "
          f"minutes {med([(when(s['end']) - when(s['start'])) / 60 for s in S]):.0f}")
    print("| what brought it in | tokens a session | share |\n|---|---:|---:|")
    for k, v in T.most_common(12):
        print(f"| {k} | {v / n:,.0f} | {v / tot:.1%} |")


def levers(title, S):
    left = [(s, remaining(s)) for s in S if not s["handed"]]
    known = [(s, x) for s, x in left if x is not None]
    print(f"\n### Levers, {title}: {len(S)} capped, {len(left)} stops, {len(known)} whose remaining work a later hand-in shows "
          f"(median {med([x for _, x in known]):,.0f} tokens)")
    print("| lever | tokens off the peak, median: none read back / half | stops that would have finished under the cap: none / half |\n|---|---:|---:|")
    for what, cut in LEVERS:
        def off(s):
            return sum(cut(r) * r["tokens"] / r["bytes"] for r in s["results"] if r["bytes"])
        d = med([off(s) for s in S])
        fin = [sum(s["peak"] - off(s) * f + x <= CAP for s, x in known) for f in (1, 0.5)]
        print(f"| {what} | {d:,.0f} / {d / 2:,.0f} | {fin[0]} / {fin[1]} of {len(known)} |")


late = lambda s: s["start"] >= "2026-12-21"
early = lambda s: s["start"] < "2026-12-20T16:31"
print(f"sessions {len(R)}; past the cap {len(capped)}, of them stopped {len(stops)}, handed in within the band {len(capped) - len(stops)}")
print(f"handed in under the cap {len(under)}; matched {len(match)}, {other} without one of their kind and day")
print("capped by kind", dict(collections.Counter(s["kind"] for s in capped)), "matched", dict(collections.Counter(s["kind"] for s in match)))
print("\n## By start day and model\n| day | model | sessions | past the cap | kB a call, median | calls, median |\n|---|---|---:|---:|---:|---:|")
days = collections.defaultdict(list)
for s in R:
    days[s["start"][:10], s["model"], "491" if s["task"][:3] == "491" and s["kind"] == "fix" else "other"].append(s)
for k in sorted(days, key=str):
    S = days[k]
    print(f"| {k[0]} | {k[1]}, {k[2]} | {len(S)} | {sum(s['peak'] > CAP for s in S)} | {med([sum(r['bytes'] for r in s['results']) / s['calls'] for s in S]) / 1000:.1f} | {med([s['calls'] for s in S])} |")
print("\n## What filled the context")
table("past the cap", capped); table("matched, handed in under it", match)
for kind in ("fix", "fixup", "build-half"):
    table(f"past the cap, {kind}", [s for s in capped if s["kind"] == kind])
    table(f"matched, {kind}", [s for s in match if s["kind"] == kind])
table("past the cap, started before the read bar (12-20 16:31Z)", [s for s in capped if early(s)])
table("past the cap, started 12-21 on", [s for s in capped if late(s)])
print("\n## The levers, estimated")
levers("all", capped); levers("started 12-21 on", [s for s in capped if late(s)])
print("\n## The stop and the next builder")
rows = [(s, after(s)) for s in stops]
have = [(s, n) for s, n in rows if n]
gap = [(when(n["start"]) - when(s["end"])) / 60 for s, n in have]
read = [(when(n["edit"][0]) - when(n["start"])) / 60 for _, n in have if n["edit"]]
print(f"{len(have)} of {len(stops)} stops had a next session; minutes to it: median {med(gap):.1f}, max {max(gap):.0f}; its minutes to its first edit: median {med(read):.1f}, "
      f"sum {sum(read):.0f} over {len(read)}; its context there: median {med([n['edit'][2] for _, n in have if n['edit']]):,.0f}; next past the cap too: {sum(n['peak'] > CAP for _, n in have)}")
print("\n## What the stops still needed\ntokens at the stop + the later sessions' growth past their first edits, to the hand-in")
need = sorted(s["peak"] + x for s in stops if (x := remaining(s)) is not None)
print(f"{len(need)} known: median {med(need):,.0f}; " + "; ".join(f"at most {c:,}: {sum(n <= c for n in need)}" for c in (340_000, 360_000, 400_000, 500_000, 600_000)))
print("\n## Each session past the cap\n| task | kind | start | min | calls | first | at first edit | end | outcome | min to next | next's min to edit | reads | own words |\n|---|---|---|---:|---:|---:|---:|---:|---|---:|---:|---:|---:|")
for s in sorted(capped, key=lambda s: s["start"]):
    n = after(s) if not s["handed"] else None
    rd = sum(v for k, v in s["kinds"].items() if k in READS)
    wait = f"{(when(n['start']) - when(s['end'])) / 60:.0f}" if n else "-"
    toedit = f"{(when(n['edit'][0]) - when(n['start'])) / 60:.0f}" if n and n["edit"] else "-"
    print(f"| {name(s)} | {s['kind']} | {s['start'][5:16]} | {(when(s['end']) - when(s['start'])) / 60:.0f} | {s['calls']} | {s['first']:,} | "
          f"{s['edit'][2] if s['edit'] else 0:,} | {s['last']:,} | {'handed in' if s['handed'] else 'stopped'} | {wait} | {toedit} | {rd:,.0f} | {s['kinds']['own words']:,} |")
print("\n## The ten largest results of each session past the cap, tokens and kind")
for s in sorted(capped, key=lambda s: s["start"]):
    top = sorted(s["results"], key=lambda r: -r["tokens"])[:10]
    print(f"- {name(s)} {s['start'][5:16]}: " + "; ".join(f"{r['tokens']:,} {r['kind']}" for r in top))
print("\n## Context at the first edit, and whether the session then passed the cap")
bands = ((0, 100_000), (100_000, 150_000), (150_000, 200_000), (200_000, 250_000), (250_000, 400_000))
for a, b in bands:
    S = [s for s in R if s["edit"] and a <= s["edit"][2] < b]
    print(f"- {a:,} to {b:,}: {len(S)} sessions, {sum(s['peak'] > CAP for s in S)} past the cap, {sum(s['handed'] for s in S)} handed in")
print("\n## One call holding several reads (its result over 8 kB, no range or named whole read over the bar)")
for what, S in (("past the cap, 12-21 on", [s for s in capped if late(s)]), ("past the cap, before the bar", [s for s in capped if early(s)])):
    big = [r for s in S for r in s["results"] if r["kind"] in READS and r["bytes"] > 8000]
    many = [r for r in big if not ranged(r) and not whole(r)]
    allr = [r for s in S for r in s["results"] if r["kind"] in READS]
    print(f"- {what}: reads {sum(r['tokens'] for r in allr) / len(S):,.0f} tokens a session; in results over 8 kB {sum(r['tokens'] for r in big) / len(S):,.0f}; of that by many reads in one call {sum(r['tokens'] for r in many) / len(S):,.0f}")
print("\n## `make` output by target, tokens a session: past the cap / matched")
T = [collections.Counter(), collections.Counter()]
for i, S in enumerate((capped, match)):
    for s in S:
        for k, v in s["kinds"].items():
            if k.startswith("make "):
                T[i][k] += v / len(S)
print("; ".join(f"{k} {v:,.0f} / {T[1][k]:,.0f}" for k, v in T[0].most_common(8)))
print(f"\nown words: tool inputs typed {sum(s['typed'] for s in capped) / len(capped) / 1000:.0f} kB a session past the cap, {sum(s['typed'] for s in match) / len(match) / 1000:.0f} matched; text said {sum(s['said'] for s in capped) / len(capped) / 1000:.1f} and {sum(s['said'] for s in match) / len(match) / 1000:.1f} kB")
