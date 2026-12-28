#!/usr/bin/env python3
"""Where the time goes after a failed promotion (525 T06): each second from the failed test to the next promotion goes to one part.

Run: python3 -I after_failure.py [--gap | --each | --known]   (read-only; the window is fixed below, so it gives the same again)
The parts, their order and what each row of the log says: results.md beside this file.
"""
import bisect, glob, json, os, re, statistics, subprocess, sys
from datetime import datetime, timezone

GIT = "/diagram/.git"
TRIES = f"{GIT}/l7r-lane/attempts"  # one output a run, a run cut off having no row in the log
BEGIN, END = "2026-12-22T00:00:00Z", "2026-12-25T21:14:00Z"
# A batch's code put on `develop` by a session, for the runner that could not: the words those moves are given.
BY_HAND = re.compile(r"takes staging's .* by hand|check-\d+ by hand|tested batch, merged by hand")
# The order: a second goes to the first part that holds it.
PARTS = ["to the run's end", "develop's answer", "the search", "the next batch's run", "the runner stopped",
         "the taking out", "the repair builder's start", "the wait for a repair", "nothing new to test",
         "sorting out, between steps", "the next snapshot", "the promotion itself", "unexplained"]


def sec(s):
    return datetime.fromisoformat(s.replace("Z", "+00:00")).timestamp()


def iso(t):
    return datetime.fromtimestamp(t, timezone.utc).strftime("%m-%d %H:%M:%S")


def spans_to_parts(a, b, spans):
    """Each second of [a, b) to the first part whose span holds it; what none holds is unexplained."""
    cuts = sorted({a, b} | {min(max(x, a), b) for _, s, e in spans for x in (s, e)})
    out = []
    for s, e in zip(cuts, cuts[1:]):
        held = {p for p, x, y in spans if x <= s and e <= y}
        part = next((p for p in PARTS if p in held), "unexplained")
        if out and out[-1][0] == part:
            out[-1][2] = e
        else:
            out.append([part, s, e])
    return out


def total(pieces):
    t = dict.fromkeys(PARTS, 0.0)
    for p, s, e in pieces:
        t[p] += e - s
    return t


def known():
    """A made case whose answer is known by hand: 100 s, of which 20 run's end, 30 search (10 under a run), 10 left over."""
    got = total(spans_to_parts(0, 100, [("to the run's end", 0, 20), ("the search", 10, 50), ("the wait for a repair", 40, 90)]))
    want = {"to the run's end": 20, "the search": 30, "the wait for a repair": 40, "unexplained": 10}
    assert {k: v for k, v in got.items() if v} == want, got
    print("the known case: 20 + 30 + 40 + 10 = 100, as worked out by hand")


def lines(path):
    with open(path, errors="replace") as f:
        for l in f:
            try:
                yield json.loads(l)
            except ValueError:
                pass


def load():
    lane = [r for r in lines(f"{GIT}/l7r-lane/lane.jsonl") if BEGIN <= r.get("utc", "") <= END
            and (r.get("tier") == "check" or str(r.get("batch", "")).startswith("check") or r["event"] == "revert")]
    lane.sort(key=lambda r: sec(r["utc"]))
    red = []
    for f in glob.glob(f"{GIT}/l7r-events/*.jsonl"):
        with open(f, errors="replace") as h:
            for l in h:
                if '"step":"test"' in l and 'worktrees/check"' in l:
                    r = json.loads(l)
                    if r.get("code") and BEGIN <= r["t"] <= END and r["clone"].endswith("/check"):
                        red.append(sec(r["t"]))
    tips = []
    with open(f"{GIT}/logs/refs/heads/staging") as f:
        for l in f:
            w = l.split("\t")[0].split()
            tips.append((int(w[-2]), w[1]))
    said = subprocess.run(["git", "--git-dir", GIT, "log", "--format=%H %s", "--since=2026-12-20", "staging", "develop"],
                          capture_output=True, text=True, check=True).stdout
    subjects = dict(l.split(" ", 1) for l in said.splitlines() if " " in l)
    hand = []
    with open(f"{GIT}/logs/refs/heads/develop") as f:
        for l in f:
            w, _, word = l.partition("\t")
            w = w.split()
            if sec(BEGIN) <= int(w[-2]) <= sec(END) and BY_HAND.search(word + subjects.get(w[1], "")):
                hand.append(int(w[-2]))
    return lane, sorted(set(red)), tips, subjects, hand


def ran(r):
    return sec(r["utc"]) - 60 * r.get("minutes", 0)


def spans(lane, red, tips, subjects):
    """Every span of the log, by part, and each failure: its batch, the moment of its failed test and how that was known."""
    out, fails, snap = [], [], {}
    at = [t for t, _ in tips]
    prev = None  # the end of the step before, of the batch being sorted out
    out_since, last_run, sorting, last_id = None, None, False, ""
    for i, r in enumerate(lane):
        t, ev = sec(r["utc"]), r["event"]
        if ev == "snapshot":
            snap[r["id"]] = r
            if prev is not None:
                # `staging`'s tip already run and red, or `develop`'s own: nothing to test before the next arrival
                k = bisect.bisect_right(at, prev) - 1
                came = at[k + 1] if k + 1 < len(at) else t
                if tips[k][1] == last_run and came < t:
                    out.append(("nothing new to test", prev, came))
                out.append(("the next snapshot", prev, t))
            nxt = next((x for x in lane[i + 1:] if x.get("id") == r["id"] and x["event"] == "run"
                        or x["event"] in ("stop", "restart", "snapshot")), None)
            if nxt is not None:
                out.append(("the next batch's run", t, sec(nxt["utc"])))
                prev = sec(nxt["utc"])
            last_run = r["snapshot"]
        elif ev == "run" and not r.get("prefix"):
            prev, sorting, last_id = t, bool(r["code"]), r["id"]
            if r["code"]:
                a = sec(snap[r["id"]]["utc"]) if r["id"] in snap else ran(r)
                k = bisect.bisect_left(red, a)
                if k < len(red) and red[k] <= t + 1:
                    f, how = red[k], "test row"
                else:  # a check that is no test: its own minutes, and those after it, back from the run's end
                    names = [c["target"] for c in r.get("checks", [])]
                    first = next((n for n, c in enumerate(r.get("checks", [])) if c["code"]), None)
                    f = t if first is None else t - 60 * sum(c["minutes"] for c in r["checks"][first + 1:])
                    how = "run row" if names else "run's end"
                fails.append({"id": r["id"], "at": min(f, t), "how": how, "end": t, "red": r["red"]})
                out.append(("to the run's end", min(f, t), t))
        elif ev in ("probe", "recheck") or (ev == "run" and r.get("prefix")):
            a = ran(r) if "minutes" in r else prev or t
            out.append(("develop's answer" if ev == "probe" else "the search", a, t))
            if prev is not None:
                out.append(("sorting out, between steps", prev, t))
            prev = t
        elif ev == "attribute":
            if prev is not None:
                out.append(("sorting out, between steps", prev, t))
            prev = t
        elif ev in ("revert", "eject"):
            if prev is not None:
                out.append(("the taking out", prev, t))
            prev, out_since, sorting = t, t, False
        elif ev == "owed" and r.get("why") == "check-red":
            out.append(("the repair builder's start" if out_since == prev else "sorting out, between steps", prev or t, t))
            prev, sorting = t, bool(r.get("unnamed"))  # `unnamed`: the search goes on
        elif ev == "waits":
            word = f"repair {r['repair']}"
            came = next((x for x, c in tips if x > t and word in subjects.get(c, "")), None)
            nxt = next((sec(x["utc"]) for x in lane[i + 1:] if x["event"] == "snapshot"), t)
            # a snapshot of what stands before the cut is no end of the wait, and its own run comes first in the order
            out.append(("the wait for a repair", t, came if came else nxt))
        elif ev == "stop" or ev == "restart":
            if prev is not None:  # what the runner was at when it stopped: sorting a failure out, or on its way to a snapshot
                cut = sorting and any(prev < os.path.getmtime(f) <= t + 5 for f in glob.glob(f"{TRIES}/{last_id}-*.log"))
                out.append(("the search" if cut else "sorting out, between steps" if sorting else "the next snapshot", prev, t))
            back = next((x for x in lane[i + 1:] if x["event"] == "start"), None)
            if back is not None:
                out.append(("the runner stopped", t, sec(back["utc"])))
                prev = max(prev or 0, sec(back["utc"]))
        elif ev == "moved":
            out.append(("the promotion itself", prev or t, t))
            prev = t
    return out, fails


def main():
    how = sys.argv[1] if len(sys.argv) > 1 else ""
    known()
    lane, red, tips, subjects, hand = load()
    sp, fails = spans(lane, red, tips, subjects)
    rows = [sec(r["utc"]) for r in lane if r["event"] == "moved"]  # a green prefix of the red batch counts
    moves = sorted([sec(r["utc"]) for r in lane if r["event"] == "moved" and not r.get("prefix")] + hand)
    m = [(min((x for x in rows if x > f["at"]), default=f["at"]) - f["at"]) / 60 for f in fails]
    print(f"to the next `moved` row, a red batch's own green part included: median {statistics.median(m):.1f} min")
    for f in fails:
        k = bisect.bisect_right(moves, f["at"])
        f["next"] = moves[k] if k < len(moves) else None
    left = [f["id"] for f in fails if f["next"] is None]
    fails = [f for f in fails if f["next"] is not None]
    # failures before the same promotion are one stretch, its seconds counted once
    ends = {}
    for f in fails:
        ends.setdefault(f["next"], []).append(f)
    whole, parts, worst = 0.0, dict.fromkeys(PARTS, 0.0), {p: [] for p in PARTS}
    stretches = []
    for end, fs in sorted(ends.items()):
        a = min(f["at"] for f in fs)
        pieces = spans_to_parts(a, end, sp)
        t = total(pieces)
        if abs(sum(t.values()) - (end - a)) > 0.5:
            sys.exit(f"the parts and the whole differ at {fs[0]['id']}")
        whole += end - a
        for p in PARTS:
            parts[p] += t[p]
            worst[p].append((t[p], fs[0]["id"]))
        stretches.append((a, end, fs, t, pieces))
    m = [(f["next"] - f["at"]) / 60 for f in fails]
    runs = sum(1 for r in lane if r["event"] == "run" and not r.get("prefix"))
    print(f"{BEGIN} to {END}: {runs} batches run, {len(fails) + len(left)} red, {len(left)} with no promotion after ({left})")
    print(f"failed moment from: {dict((h, sum(f['how'] == h for f in fails)) for h in ('test row', 'run row', 'run\'s end'))}")
    print(f"failure to next promotion, each red: median {statistics.median(m):.1f} min, mean {statistics.mean(m):.1f}, longest {max(m):.1f}")
    print(f"{sum(end in hand for end in ends)} of the stretches ended by a move by hand")
    print(f"{len(stretches)} stretches without a promotion, {whole / 60:.1f} min in all; parts add to {sum(parts.values()) / 60:.1f}\n")
    print(f"{'part':32}{'min':>8}{'share':>8}{'stretches':>11}{'median':>8}{'largest':>9}  its first red")
    for p, v in sorted(parts.items(), key=lambda x: -x[1]):
        some = sorted(x for x in worst[p] if x[0] > 0)
        if some:
            print(f"{p:32}{v / 60:8.1f}{100 * v / whole:7.1f}%{len(some):11}{statistics.median(x[0] for x in some) / 60:8.1f}"
                  f"{some[-1][0] / 60:9.1f}  {some[-1][1]}")
    if how == "--each":
        print()
        for a, end, fs, t, _ in stretches:
            print(iso(a), f"{(end - a) / 60:6.1f}", " ".join(f["id"][6:] for f in fs), "|",
                  "; ".join(f"{p} {v / 60:.1f}" for p, v in t.items() if v >= 30))
    if how == "--gap":
        g = [sec("2026-12-25T13:13:05Z"), sec("2026-12-25T13:36:53Z")]
        print("\n2026-12-25, the stretch of check-3957:")
        for a, end, fs, _, pieces in stretches:
            if a <= g[0] < end:
                for p, s, e in pieces:
                    print(f"  {iso(s)[6:]} to {iso(e)[6:]}  {e - s:6.0f} s  {p}")


if __name__ == "__main__":
    main()
