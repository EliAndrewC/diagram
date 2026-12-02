"""472 T01 (c), (f): the static-runs guard's firings joined to the event log.

Usage: python3 -I noticejoin.py <events dir> <SINCE ISO> <UNTIL ISO>

Each guard-log entry of the static-runs guard (~/.claude/guard-log/*.json) is joined to the PreToolUse line of the same
session within 3 s whose make targets match the rule (decide for the notice, a check for the rest), which gives its
agent (`by`, else the main session), feature and task.
- noticed/decide-before-closing-checks: FOLLOWED where that caller's next of {a check started that ran (static,
  hooks-test, quick, closing-checks, builder-checks), a `make decide`, a code edit} is a check start.
- blocked/closing-check-foreground: RELAUNCHED where the caller ran a check in the background within 10 minutes.
- escaped/static-ok and blocked/third-static: listed by feature and task (SC-005's escape list).
"""
import collections, json, os, sys
from datetime import datetime, timezone

CHECKS = {"static", "hooks-test", "quick", "closing-checks", "builder-checks"}
FEATS = {"451": "451-time-retro-and-efficiency.jsonl", "449": "449-rust-codebase.jsonl"}


def ts(t):
    base = datetime.strptime(t[:19], "%Y-%m-%dT%H:%M:%S").replace(tzinfo=timezone.utc).timestamp()
    frac = t[19:].rstrip("Z")
    return base + (float("0" + frac) if frac.startswith(".") else 0.0)


def makes(d):
    m = set([d["make"]]) if d.get("make") else set()
    return m | set(d.get("makes") or [])


def is_code(p):
    return bool(p) and "/specs/" not in p and "/.git/" not in p and not p.endswith(".md")


def main():
    evdir, A, B = sys.argv[1:4]
    ev = []
    for f, p in FEATS.items():
        with open(os.path.join(evdir, p)) as fh:
            for line in fh:
                try:
                    d = json.loads(line)
                except Exception:
                    continue
                if A <= d.get("t", "") < "2026-12-02" and d.get("ev") in ("PreToolUse", "PostToolUse"):
                    d["_f"] = f
                    ev.append(d)
    ev.sort(key=lambda d: d["t"])
    post = {d["id"]: d for d in ev if d["ev"] == "PostToolUse" and "id" in d}
    pres = [d for d in ev if d["ev"] == "PreToolUse"]
    by_sid = collections.defaultdict(list)
    for d in pres:
        by_sid[d.get("sid")].append(d)
    actor = collections.defaultdict(list)  # (sid, by) -> events
    for d in ev:
        actor[(d.get("sid"), d.get("by"))].append(d)

    gl = os.path.expanduser("~/.claude/guard-log")
    a0 = A[:4] + A[5:7] + A[8:10] + "T" + A[11:13] + A[14:16] + A[17:19]
    b0 = B[:4] + B[5:7] + B[8:10] + "T" + B[11:13] + B[14:16] + B[17:19]
    out = collections.Counter()
    lists = collections.defaultdict(list)
    for name in sorted(os.listdir(gl)):
        if not (a0 <= name < b0):
            continue
        try:
            g = json.load(open(os.path.join(gl, name)))
        except Exception:
            continue
        if g.get("guard") != "static-runs":
            continue
        rule = f"{g.get('event')}/{g.get('rule')}"
        t = ts(g["utc"])
        want = {"decide"} if "decide" in rule else CHECKS
        cand = [d for d in by_sid.get(g.get("session"), []) if abs(ts(d["t"]) - t) <= 3 and makes(d) & want]
        if not cand:
            out[(rule, "unjoined")] += 1
            continue
        d = min(cand, key=lambda d: abs(ts(d["t"]) - t))
        key = (d.get("sid"), d.get("by"))
        later = [e for e in actor[key] if e["t"] > d["t"]]
        if rule == "noticed/decide-before-closing-checks":
            verdict = "end"
            for e in later:
                if e["ev"] == "PreToolUse" and makes(e) & CHECKS and e.get("id") in post:
                    verdict = "followed"
                    break
                if e["ev"] == "PreToolUse" and "decide" in makes(e):
                    verdict = "decide again first"
                    break
                if e["ev"] == "PostToolUse" and e.get("tool") in ("Edit", "Write", "NotebookEdit") and is_code(e.get("path")):
                    verdict = "code edit first"
                    break
            out[(rule, verdict)] += 1
        elif rule == "blocked/closing-check-foreground":
            verdict = "not relaunched"
            for e in later:
                if ts(e["t"]) - ts(d["t"]) > 600:
                    break
                if e["ev"] == "PostToolUse" and makes(e) & CHECKS and e.get("bg"):
                    verdict = "relaunched in background"
                    break
            out[(rule, verdict)] += 1
        else:
            out[(rule, "joined")] += 1
        lists[rule].append((g["utc"], d["_f"], d.get("task", "-"), "builder" if d.get("by") else "main",
                            (g.get("command") or "")[:110].replace("\n", " ")))
    for k, v in sorted(out.items()):
        print(v, *k)
    for rule in ("escaped/static-ok", "escaped/foreground-ok", "blocked/third-static", "blocked/closing-check-foreground"):
        print(f"\n== {rule}: {len(lists[rule])}")
        per = collections.Counter((f, t) for _, f, t, _, _ in lists[rule])
        print("   by task:", ", ".join(f"{f} {t}:{v}" for (f, t), v in per.most_common()))
        for row in lists[rule]:
            print("  ", *row)


main()
