"""472 T01 (c) and (f): static runs per task (451 SC-005) and the closing tail after 451 T55 (T55's after-measurement).

Reads the clone's event logs (451's and 449's, the two features worked 2026-11-21..22) and the guard log.
Usage: python3 -I eventlog.py <events dir> <A ISO> <B ISO> [<static-day A> <static-day B>]

(c) per (feature, task): `make static` and `make closing-checks` calls that RAN (a PreToolUse with its PostToolUse, by id),
    the static-runs guard's count; a task over 2 is listed (its STATIC_OK escapes are noticejoin.py's, joined by session and
    second to the task).
(f) per builder (a `general-purpose` or `claude` SubagentStart, by `aid`): its last code edit (an Edit/Write/NotebookEdit
    PostToolUse whose `path` is outside specs/, .git/ and not Markdown - T55's reading), then in the tail after it:
    each closing check started (static, hooks-test, quick, closing-checks, builder-checks), foreground (PostToolUse with no
    `bg`) minutes and background count; IDLE = from the builder's own transcript, each gap from an assistant turn that ended
    with no tool call (it stopped to wait) to the background-task notification that woke it, after L, split by what the
    notification's tool call was (its own checks, an agent, another run, unmatched: no tool-use id it made); and
    whether `make decide` came before the tail's first check start.
"""
import collections, json, os, re, sys

CHECKS = {"static", "hooks-test", "quick", "closing-checks", "builder-checks"}
BUILDER_KINDS = {"general-purpose", "claude"}


def load(path, a, b):
    out = []
    with open(path) as fh:
        for line in fh:
            t = line[6:30]
            try:
                d = json.loads(line)
            except Exception:
                continue
            t = d.get("t", "")
            if a <= t < b:
                out.append(d)
    return out


def makes(d):
    m = set()
    if d.get("make"):
        m.add(d["make"])
    for x in d.get("makes") or []:
        m.add(x)
    return m


def is_code(path):
    if not path:
        return False
    return "/specs/" not in path and "/.git/" not in path and not path.endswith(".md")


def iso_ms(t):
    # 2026-11-22T10:30:32.525Z -> seconds since epoch-ish (good within a month)
    from datetime import datetime, timezone
    return datetime.strptime(t[:19], "%Y-%m-%dT%H:%M:%S").replace(tzinfo=timezone.utc).timestamp() + float("0" + t[19:23].rstrip("Z") if t[19:20] == "." else 0)


_INDEX = None


def transcript_idle(aid, L):
    """IDLE in the tail, read from the builder's own transcript: each background-task notification after L whose
    preceding entry was the builder's own assistant turn ending with no tool call (it had stopped to wait) books
    the gap from that turn to the notification. Returns (minutes, waits)."""
    global _INDEX
    if _INDEX is None:
        _INDEX = {}
        root = os.path.expanduser("~/.claude/projects")
        for proj in os.listdir(root):
            pp = os.path.join(root, proj)
            if not os.path.isdir(pp):
                continue
            for sess in os.listdir(pp):
                sd = os.path.join(pp, sess, "subagents")
                if os.path.isdir(sd):
                    for n in os.listdir(sd):
                        if n.startswith("agent-") and n.endswith(".jsonl"):
                            _INDEX.setdefault(n[6:-6], os.path.join(sd, n))
    path = _INDEX.get(aid)
    if not path:
        return collections.Counter(missing=0), collections.Counter(missing=1)
    prev_t = None
    prev_waiting = False
    mins = collections.Counter()
    n = collections.Counter()
    uses_by_id = {}
    with open(path) as fh:
        for line in fh:
            try:
                d = json.loads(line)
            except Exception:
                continue
            t = d.get("timestamp")
            typ = d.get("type")
            if not t or typ not in ("assistant", "user"):
                continue
            c = (d.get("message") or {}).get("content")
            if typ == "user":
                text = c if isinstance(c, str) else " ".join(
                    x.get("text", "") for x in (c or []) if isinstance(x, dict) and x.get("type") == "text")
                if "task-notification" in text or "SYSTEM NOTIFICATION" in text:
                    if prev_waiting and prev_t and t > L:
                        gap = iso_ms(t) - iso_ms(prev_t)
                        if gap > 0:
                            m = re.search(r"<tool-use-id>([^<]+)</tool-use-id>", text)
                            kind = classify(uses_by_id.get(m.group(1)) if m else None)
                            mins[kind] += gap / 60
                            n[kind] += 1
                prev_waiting = False
                prev_t = t
            else:
                uses = False
                for x in c if isinstance(c, list) else []:
                    if isinstance(x, dict) and x.get("type") == "tool_use":
                        uses = True
                        uses_by_id[x.get("id")] = (x.get("name"), json.dumps(x.get("input"))[:2000])
                prev_waiting = not uses
                prev_t = t
    return mins, n


CHECK_WORDS = re.compile(r"closing-checks|builder-checks|make static|hooks-test|make quick|crate-checks|closing")


def classify(use):
    """What the builder waited on: its own checks (a check target, or a wait on a check's log), an agent (a review), other."""
    if use is None:
        return "unmatched"
    name, inp = use
    if name == "Agent":
        return "agent"
    if CHECK_WORDS.search(inp):
        return "checks"
    return "other"


def main():
    evdir, A, B = sys.argv[1:4]
    SA, SB = (sys.argv[4], sys.argv[5]) if len(sys.argv) > 5 else (A, B)
    feats = {"451": "451-time-retro-and-efficiency.jsonl", "449": "449-rust-codebase.jsonl"}
    lo = min(A, SA)
    hi = max(B, SB)
    allev = {f: load(os.path.join(evdir, p), lo, "2026-11-24") for f, p in feats.items()}

    # ---- (c) static runs per task on the static day
    print(f"== (c) static runs per task, {SA} to {SB}")
    for f, evs in allev.items():
        post = {d["id"] for d in evs if d.get("ev") == "PostToolUse" and "id" in d}
        runs = collections.Counter()
        for d in evs:
            if d.get("ev") != "PreToolUse" or not (SA <= d["t"] < SB):
                continue
            m = makes(d)
            if m & {"static", "closing-checks"} and d.get("id") in post:
                runs[d.get("task", "-")] += 1
        n = len(runs)
        over = {k: v for k, v in runs.items() if v > 2}
        print(f"feature {f}: {n} tasks ran static/closing-checks, {sum(runs.values())} runs; median "
              f"{sorted(runs.values())[n // 2] if n else 0}; over 2: {len(over)} -> " +
              ", ".join(f"{k}:{v}" for k, v in sorted(over.items(), key=lambda kv: -kv[1])))
        print("   all:", ", ".join(f"{k}:{v}" for k, v in sorted(runs.items(), key=lambda kv: -kv[1])))

    # ---- (f) closing tail per builder, window A..B (builders started in it)
    print(f"\n== (f) closing tails of builders started {A} to {B}")
    tot = collections.Counter()
    rows = []
    for f, evs in allev.items():
        kinds = {d["aid"]: d.get("agent") for d in evs if d.get("ev") == "SubagentStart" and A <= d["t"] < B}
        by = collections.defaultdict(list)
        for d in evs:
            if d.get("by") in kinds:
                by[d["by"]].append(d)
        bgend = {d["id"]: d["t"] for d in evs if d.get("ev") == "BgEnd" and "id" in d}
        for aid, kind in kinds.items():
            if kind not in BUILDER_KINDS:
                continue
            es = sorted(by.get(aid, []), key=lambda d: d["t"])
            edits = [d["t"] for d in es if d.get("ev") == "PostToolUse" and d.get("tool") in ("Edit", "Write", "NotebookEdit")
                     and is_code(d.get("path"))]
            if not edits:
                continue
            L = edits[-1]
            pre = {d["id"]: d for d in es if d.get("ev") == "PreToolUse" and "id" in d}
            postd = {d["id"]: d for d in es if d.get("ev") in ("PostToolUse", "PostToolUseFailure") and "id" in d}
            fg_min = 0.0
            fg_n = bg_n = 0
            windows = []
            first_check = None
            first_decide = None
            for i, d in pre.items():
                if d["t"] <= L:
                    continue
                m = makes(d)
                if "decide" in m and (first_decide is None or d["t"] < first_decide):
                    first_decide = d["t"]
                if not (m & CHECKS):
                    continue
                p = postd.get(i)
                if p is None:
                    continue  # refused
                if first_check is None or d["t"] < first_check:
                    first_check = d["t"]
                if p.get("bg"):
                    bg_n += 1
                    end = bgend.get(i)
                    if end:
                        windows.append((iso_ms(d["t"]), iso_ms(end)))
                else:
                    fg_n += 1
                    fg_min += (p.get("ms") or 0) / 60000
            idle, notes = transcript_idle(aid, L)
            decide_first = bool(first_decide and (first_check is None or first_decide < first_check))
            rows.append((f, aid, L, fg_n, round(fg_min, 1), bg_n, round(sum(idle.values()), 1), round(idle['checks'], 1), sum(notes.values()), decide_first))
            tot["builders"] += 1
            tot["with a check"] += 1 if (fg_n + bg_n) else 0
            tot["fg calls"] += fg_n
            tot["bg calls"] += bg_n
            tot["fg min"] += fg_min
            for k, v in idle.items():
                tot["idle min " + k] += v
            for k, v in notes.items():
                tot["idle waits " + k] += v
            tot["decide before first check"] += 1 if decide_first else 0
    print("| feature | builder | last code edit | fg checks | fg min | bg checks | idle min | of it on checks | idle waits | decide first |")
    print("|---|---|---|---|---|---|---|---|---|---|")
    for r in sorted(rows, key=lambda r: r[2]):
        print("| " + " | ".join(str(x) for x in r) + " |")
    print({k: (round(v, 1) if isinstance(v, float) else v) for k, v in tot.items()})


main()
