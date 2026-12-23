#!/usr/bin/env python3
# 499 T16: which cut would save builders' context most - a smaller return from a read, fewer rules a builder is
# told to read, or smaller tasks - each estimated from 499 T15's transcripts.
#
# Reads 499 T15's sessions.jsonl (rebuilt by its measure.py) and, for each session, the transcript it names, for
# every API call's time and context. A cut is applied to the results it reaches; a call's context falls by the
# tokens cut from results before it (2.07 bytes a token, 499 T15's figure); a capped session STAYS UNDER the cap
# when no call's lowered context passes 300,000. Tokens SPENT fall, for each cut result, by its tokens times the
# calls after it (each later call reads it again from the cache).
#
# Usage: python3 -I estimate.py sessions.jsonl UNTIL_ISO > tables.txt
import json
import os
import statistics
import sys

CAP = 300_000
BPT = 2.07
ROOT = os.path.expanduser("~/.claude/projects")
READS = ("Bash shell read whole (cat)", "Bash shell read part (sed, head, tail)", "Bash re-read of a saved output")
RULES_BYTES = 19_906 + 3_336  # common.md and fix.md as 499 T15 measured them


def calls_of(path):
    seen = {}
    with open(os.path.join(ROOT, path), encoding="utf-8", errors="replace") as fh:
        for line in fh:
            try:
                r = json.loads(line)
            except ValueError:
                continue
            if r.get("type") != "assistant":
                continue
            m = r.get("message") or {}
            u = m.get("usage") or {}
            ctx = u.get("input_tokens", 0) + u.get("cache_creation_input_tokens", 0) + u.get("cache_read_input_tokens", 0)
            seen.setdefault(m.get("id"), (r.get("timestamp"), ctx))
    return sorted(seen.values())


def q(xs):
    xs = sorted(xs)
    if not xs:
        return "-"
    p = lambda f: xs[min(len(xs) - 1, int(f * len(xs)))]
    return f"median {statistics.median(xs):,.0f}, p10 {p(0.1):,.0f}, p90 {p(0.9):,.0f}"


def apply(s, calls, cuts):
    # cuts: list of (ts, bytes cut). Returns (stays under the cap, peak tokens cut, tokens spent cut).
    peak = 0
    peak_cut = 0
    for ts, ctx in calls:
        cut = sum(b for t, b in cuts if t and ts and t < ts) / BPT
        if ctx - cut > peak:
            peak = ctx - cut
            peak_cut = cut
    spent = sum(b / BPT * sum(1 for ts, _ in calls if t and ts and ts > t) for t, b in cuts)
    return peak <= CAP, peak_cut, spent


def read_cap(n, refetch, whole_only=False):
    # Each shell read or Read returns at most n bytes; refetch is the share of the cut read back by a later part read.
    # whole_only: the cap reaches only a whole read (`cat`, a Read with no range), the form a guard can see before it runs.
    def reached(kind):
        if whole_only:
            return kind == READS[0] or kind.startswith("Read whole")
        return kind in READS or kind.startswith("Read ")

    def cuts(s):
        return [(r["ts"], (r["bytes"] - n) * (1 - refetch)) for r in s["results"] if reached(r["kind"]) and r["bytes"] > n]
    return cuts


def rules_cut(share):
    # The rules read at launch shrink by share: the cut lands at the first result naming them.
    def cuts(s):
        for r in s["results"]:
            if "builder rules" in r["names"]:
                return [(r["ts"], min(r["bytes"], RULES_BYTES) * share)]
        return []
    return cuts


def main():
    rows = [json.loads(l) for l in open(sys.argv[1])]
    until = sys.argv[2]
    rows = [s for s in rows if "2026-12-17" <= s["end"] < until]
    capped = [s for s in rows if s["capped"]]
    calls = {s["file"]: calls_of(s["file"]) for s in rows}
    total_spent = sum(s["spent"] for s in rows)
    print(f"## {len(rows)} builder sessions ended 2026-12-17 to {until}, {len(capped)} met the cap; "
          f"tokens spent {total_spent:,}\n")
    print("| cut | capped sessions kept under the cap | peak tokens cut, capped sessions | tokens spent cut, all sessions |")
    print("|---|---:|---:|---:|")
    arms = [(f"a read returns at most {n // 1000} kB{', half the cut read back' if f else ''}", read_cap(n, f))
            for n in (20_000, 12_000, 8_000) for f in (0, 0.5)]
    arms += [(f"a whole read returns at most {n // 1000} kB{', half the cut read back' if f else ''}", read_cap(n, f, True))
             for n in (12_000, 8_000) for f in (0, 0.5)]
    arms += [(f"the launch rules {int(sh * 100)}% shorter", rules_cut(sh)) for sh in (0.5, 1.0)]
    for name, cut in arms:
        kept = 0
        peaks = []
        spent = 0
        for s in rows:
            ok, pc, sp = apply(s, calls[s["file"]], cut(s))
            spent += sp
            if s["capped"]:
                kept += ok
                peaks.append(pc)
        print(f"| {name} | {kept} of {len(capped)} | {q(peaks)} | {spent:,.0f} ({spent / total_spent:.1%}) |")

    # Smaller tasks: a capped session's task in two halves. Each half opens as a session does and orients itself as a
    # first session does by its first edit (that context, less the opening, is ORIENT), then does half the rest.
    firsts = [s for s in rows if not s["resume"] and s["context_at_first_edit"]]
    orient = statistics.median(s["context_at_first_edit"] - s["first_context"] for s in firsts)
    to_edit = statistics.median(s["tokens_to_first_edit"] for s in firsts)
    halves = []
    kept = 0
    for s in capped:
        work = s["peak_context"] - s["first_context"] - orient
        half = s["first_context"] + orient + work / 2
        halves.append(half)
        kept += half <= CAP
    print(f"\n## Smaller tasks: a capped session's task in two halves\n")
    print(f"- a first session's orientation (context at its first edit less its opening): median {orient:,.0f} tokens "
          f"over {len(firsts)} first sessions that edited; tokens spent to that edit, median {to_edit:,.0f}")
    print(f"- each half's peak: {q(halves)}; capped sessions kept under the cap: {kept} of {len(capped)}")
    print(f"- the cost: one more session for each split task, about {to_edit:,.0f} tokens spent to orient it "
          f"({to_edit * len(capped):,.0f} over the {len(capped)}, {to_edit * len(capped) / total_spent:.1%} of all spent), "
          f"and a split decided before the task is built, where its size is not known")


if __name__ == "__main__":
    main()
