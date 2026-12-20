#!/usr/bin/env python3
# 499 T15: the tables of results.md, from measure.py's sessions (one JSON line a builder session).
#
# Usage: python3 -I analyze.py sessions.jsonl UNTIL_ISO
# Population: every pool builder session that ended in [2026-12-17T00:00Z, UNTIL), its task and kind from its brief.
import collections
import json
import statistics
import sys
from datetime import datetime

NAMED = [("494", "T83"), ("494", "T90"), ("494", "T41"), ("489", "T47"), ("496", "r644"), ("494", "T65"), ("495", "T35")]


def t(s):
    return datetime.fromisoformat(s.replace("Z", "+00:00"))


def mins(a, b):
    return (t(b) - t(a)).total_seconds() / 60


def pct(a, b):
    return f"{100 * a / b:.1f}%" if b else "-"


def q(xs):
    xs = sorted(xs)
    if not xs:
        return "-"
    p = lambda f: xs[min(len(xs) - 1, int(f * len(xs)))]
    return f"median {statistics.median(xs):,.0f}, p10 {p(0.1):,.0f}, p90 {p(0.9):,.0f}"


def group(kind):
    if kind.startswith("result: Bash make "):
        return "Bash make " + kind.split("make ", 1)[1]
    return kind


def composition(rows, title):
    tot = collections.Counter()
    cnt = collections.Counter()
    for s in rows:
        for k, (b, n) in s["kinds"].items():
            tot[group(k)] += b
            cnt[group(k)] += n
    allb = sum(tot.values())
    res = sum(b for k, b in tot.items() if k.startswith(("result: ", "Bash make ")))
    print(f"\n### {title}: {len(rows)} sessions, {allb / 1e6:.2f} MB entered context, tool results {res / 1e6:.2f} MB ({pct(res, allb)})\n")
    print("| kind | bytes | share of all | results or items | bytes a session |")
    print("|---|---:|---:|---:|---:|")
    for k, b in tot.most_common(25):
        print(f"| {k} | {b:,} | {pct(b, allb)} | {cnt[k]:,} | {b / len(rows):,.0f} |")
    rest = sum(b for k, b in tot.most_common()[25:])
    print(f"| (the other {len(tot) - 25} kinds) | {rest:,} | {pct(rest, allb)} | | |")


def make_targets(rows, title):
    tot = collections.Counter()
    cnt = collections.Counter()
    for s in rows:
        for r in s["results"]:
            if r["kind"].startswith("Bash make "):
                tot[r["kind"][10:]] += r["bytes"]
                cnt[r["kind"][10:]] += 1
    print(f"\n### {title}: make targets by bytes returned\n")
    print("| target | bytes | runs | bytes a run |")
    print("|---|---:|---:|---:|")
    for k, b in tot.most_common(12):
        print(f"| {k} | {b:,} | {cnt[k]} | {b / cnt[k]:,.0f} |")


def reads(rows, title):
    whole = part = whole_big = repeat = res_all = 0
    big_files = collections.Counter()
    names = collections.Counter()
    for s in rows:
        res_all += sum(r["bytes"] for r in s["results"])
        seen = set()
        for r in s["reads"]:
            if r["part"] == "whole":
                whole += r["bytes"]
                if r["bytes"] > 20_000:
                    whole_big += r["bytes"]
                    big_files[r["path"].split("/.worktrees/")[-1].split("/", 1)[-1]] += 1
            else:
                part += r["bytes"]
            if r["path"] in seen:
                repeat += r["bytes"]
            seen.add(r["path"])
        for r in s["results"]:
            if r["kind"].startswith("Bash shell read"):
                for k in set(r["names"]) - ({"other specs"} if "plan or tasks" in r["names"] else set()):
                    names[k] += r["bytes"]
    print(f"\n### {title}: reads\n")
    print(f"- tool results in all: {res_all:,} bytes")
    print(f"- Read whole (no offset or limit): {whole:,} ({pct(whole, res_all)} of tool results); of it files returning over 20 kB: {whole_big:,} ({pct(whole_big, res_all)})")
    print(f"- Read in part (offset or limit): {part:,} ({pct(part, res_all)})")
    print(f"- a file Read again in the same session (second and later reads, either form): {repeat:,} ({pct(repeat, res_all)})")
    print("- shell reads by the files their command names (a call naming several kinds counts under each): " + "; ".join(f"{k} {b:,} ({pct(b, res_all)})" for k, b in names.most_common()))
    for k in ("Bash shell read whole (cat)", "Bash shell read part (sed, head, tail)", "Bash re-read of a saved output"):
        rs = [r["bytes"] for s in rows for r in s["results"] if r["kind"] == k]
        big = [b for b in rs if b > 20_000]
        print(f"- {k}: {len(rs):,} results, {sum(rs):,} bytes ({pct(sum(rs), res_all)}); over 20 kB {len(big)} results, {sum(big):,} bytes ({pct(sum(big), res_all)}); a result {q(rs)} bytes")
    print("- the files most often read whole at over 20 kB: " + "; ".join(f"`{p}` {n}" for p, n in big_files.most_common(8)))


def largest(rows, title):
    print(f"\n### {title}: the largest single results\n")
    allr = sorted(((r["bytes"], r["kind"], s["feature"] + " " + s["task"][:12]) for s in rows for r in s["results"]), reverse=True)
    n = len(allr)
    over = [x for x in allr if x[0] > 20_000]
    print(f"- {n:,} results; over 20 kB: {len(over)} holding {sum(x[0] for x in over):,} bytes ({pct(sum(x[0] for x in over), sum(x[0] for x in allr))})")
    kinds = collections.Counter(x[1] for x in over)
    print("- the over-20 kB results by kind: " + "; ".join(f"{k} {v}" for k, v in kinds.most_common(10)))


def restarts(rows):
    by = collections.defaultdict(list)
    for s in rows:
        by[(s["feature"], s["task"])].append(s)
    print("\n### Restarts: a capped session followed by another of the same task\n")
    print("| task | capped session ended | next started | gap min | next: calls to first edit | min to first edit | tokens to first edit | next: calls, peak, capped |")
    print("|---|---|---|---:|---:|---:|---:|---|")
    gaps, calls, mns, toks, capped_spent, ctxs, whole = [], [], [], [], [], [], []
    tasks_capped = set()
    for key, ss in sorted(by.items()):
        ss.sort(key=lambda s: s["start"])
        for a, b in zip(ss, ss[1:]):
            if not a["capped"]:
                continue
            tasks_capped.add(key)
            g = mins(a["end"], b["start"])
            fe_c = b["first_edit_call"]
            fe_m = mins(b["start"], b["first_edit_ts"]) if b["first_edit_ts"] else None
            gaps.append(g)
            capped_spent.append(a["spent"])
            if fe_c:
                calls.append(fe_c)
                mns.append(fe_m)
                toks.append(b["tokens_to_first_edit"])
                ctxs.append(b["context_at_first_edit"])
            whole.append((b["spent"], b["calls"], mins(b["start"], b["end"])))
            print(f"| {key[0]} {key[1][:14]} | {a['end'][5:16]} | {b['start'][5:16]} | {g:.1f} | {fe_c or '-'} | {f'{fe_m:.1f}' if fe_m is not None else '-'} | {b['tokens_to_first_edit']:,} | {b['calls']}, {b['peak_context']:,}, {b['capped']} |")
    again = sum(1 for ss in by.values() for a, b in zip(sorted(ss, key=lambda s: s["start"]), sorted(ss, key=lambda s: s["start"])[1:]) if a["capped"] and b["capped"])
    print(f"\n- restarts that met the cap again: {again}")
    print(f"- restarts: {len(gaps)} over {len(tasks_capped)} tasks; gap (capped end to restart) {q(gaps)} min")
    print(f"- restart to its first edit of the tree: calls {q(calls)}; minutes {q(mns)}; tokens {q(toks)}")
    print(f"- the restart's context at its first edit (what it read back in): {q(ctxs)} tokens")
    print(f"- the restart session whole: tokens {q([w[0] for w in whole])}; calls {q([w[1] for w in whole])}; minutes {q([w[2] for w in whole])}")
    print(f"- a session's opening context (system prompt, tools, brief): {q([s['first_context'] for s in rows])} tokens")
    print(f"- the capped session's own spend (tokens): {q(capped_spent)}")
    ended = [s for ss in by.values() for s in ss if s["capped"]]
    last_capped = [k for k, ss in by.items() if sorted(ss, key=lambda s: s["start"])[-1]["capped"]]
    print(f"- capped sessions with no later session of their task in the window: {len(last_capped)}")


def per_session(rows):
    print("\n### Each session\n")
    print("| task | kind | resume | start | min | calls | peak context | tokens spent | tool results kB | results | largest kB | Read whole kB |")
    print("|---|---|---|---|---:|---:|---:|---:|---:|---:|---:|---:|")
    for s in sorted(rows, key=lambda s: s["start"]):
        rb = [r["bytes"] for r in s["results"]]
        rw = sum(r["bytes"] for r in s["reads"] if r["part"] == "whole")
        print(f"| {s['feature']} {s['task'][:14]} | {s['kind']} | {s['resume']} | {s['start'][5:16]} | {mins(s['start'], s['end']):.0f} | {s['calls']} | {s['peak_context']:,} | {s['spent']:,} | {sum(rb) / 1000:.0f} | {len(rb)} | {max(rb, default=0) / 1000:.1f} | {rw / 1000:.0f} |")


def main():
    rows = [json.loads(l) for l in open(sys.argv[1])]
    until = sys.argv[2]
    rows = [s for s in rows if s["end"] < until and s["end"] >= "2026-12-17"]
    capped = [s for s in rows if s["capped"]]
    done = [s for s in rows if not s["capped"]]
    print(f"## Population: {len(rows)} builder sessions ended 2026-12-17 to {until}; {len(capped)} met the cap, {len(done)} did not")
    for name, rs in (("capped", capped), ("not capped", done)):
        print(f"- {name}: peak context {q([s['peak_context'] for s in rs])}; calls {q([s['calls'] for s in rs])}; tool results bytes {q([sum(r['bytes'] for r in s['results']) for s in rs])}; results {q([len(s['results']) for s in rs])}; minutes {q([mins(s['start'], s['end']) for s in rs])}")
    firsts = [s for s in rows if not s["resume"]]
    print(f"- first sessions (no handoff named in the brief): {len(firsts)}, capped {sum(s['capped'] for s in firsts)} ({pct(sum(s['capped'] for s in firsts), len(firsts))})")
    kinds = collections.Counter((s["kind"], s["capped"]) for s in rows)
    print("- by brief kind (kind, capped): " + "; ".join(f"{k[0]} {k[1]}: {v}" for k, v in sorted(kinds.items())))
    print("\n## The seven named builders")
    print("\n| task | session | start | calls | peak | tool results kB | results | largest kB | Read whole kB | capped |")
    print("|---|---|---|---:|---:|---:|---:|---:|---:|---|")
    for f, tk in NAMED:
        for s in sorted(rows, key=lambda s: s["start"]):
            if s["feature"] == f and (s["task"] == tk or (tk.startswith("r") and s["kind"] == "fixup" and f + ":T34" in json.dumps(s["file"]))):
                pass
            if s["feature"] == f and s["task"] == tk:
                rb = [r["bytes"] for r in s["results"]]
                rw = sum(r["bytes"] for r in s["reads"] if r["part"] == "whole")
                print(f"| {f} {tk} | {s['file'].split('/')[-1][:8]} | {s['start'][5:16]} | {s['calls']} | {s['peak_context']:,} | {sum(rb) / 1000:.0f} | {len(rb)} | {max(rb) / 1000:.1f} | {rw / 1000:.0f} | {s['capped']} |")
    composition(capped, "Capped sessions")
    composition(done, "Sessions not capped")
    make_targets(capped, "Capped sessions")
    reads(capped, "Capped sessions")
    reads(done, "Sessions not capped")
    largest(capped, "Capped sessions")
    restarts(rows)
    per_session(rows)


if __name__ == "__main__":
    main()
