"""472 T01 (c), (e): builders' contexts (451 SC-005) and per-call speed by context (the CONTEXT_CAP_TOKENS retune).

Usage: python3 -I contexts.py <events dir> <A ISO> <B ISO>

Builders: every SubagentStart of kind general-purpose or claude (the builders; the cap reads no defined agent) in 451's and
449's event logs, started in [A, B). Each builder's own transcript (~/.claude/projects/*/<session>/subagents/agent-<aid>.jsonl):
- a CALL is an `api-request` entry and the assistant message that follows it; its CONTEXT is the message's last iteration of
  type `message` (input + cache read + cache creation; the context-cap guard's reading, 451 T68), its SECONDS the last
  entry of that message less the request's timestamp, its OUTPUT the usage's output_tokens;
- the builder's context at its first Edit/Write/NotebookEdit tool call, and its peak.
Prints the builders' table (first-edit and peak context percentiles, past 300k / 340k), and the per-call speed by context
band: calls, median seconds a call, median output tokens, median ms an output token, and the band's share of call-seconds.
"""
import collections, json, os, sys
from datetime import datetime, timezone

FEATS = ("451-time-retro-and-efficiency.jsonl", "449-rust-codebase.jsonl")


def ts(t):
    base = datetime.strptime(t[:19], "%Y-%m-%dT%H:%M:%S").replace(tzinfo=timezone.utc).timestamp()
    frac = t[19:].rstrip("Z")
    return base + (float("0" + frac) if frac.startswith(".") else 0.0)


def ctx_of(u):
    its = [i for i in (u.get("iterations") or []) if i.get("type") == "message"]
    src = its[-1] if its else u
    return (src.get("input_tokens") or 0) + (src.get("cache_read_input_tokens") or 0) + (src.get("cache_creation_input_tokens") or 0)


def pct(xs, p):
    xs = sorted(xs)
    return xs[min(len(xs) - 1, int(p * len(xs)))] if xs else 0


def main():
    evdir, A, B = sys.argv[1:4]
    builders = {}
    for p in FEATS:
        with open(os.path.join(evdir, p)) as fh:
            for line in fh:
                if '"SubagentStart"' not in line:
                    continue
                try:
                    d = json.loads(line)
                except Exception:
                    continue
                if A <= d.get("t", "") < B and d.get("agent") in ("general-purpose", "claude"):
                    builders[d["aid"]] = d.get("task", "-")
    index = {}
    root = os.path.expanduser("~/.claude/projects")
    for proj in os.listdir(root):
        for sess in os.listdir(os.path.join(root, proj)) if os.path.isdir(os.path.join(root, proj)) else []:
            sd = os.path.join(root, proj, sess, "subagents")
            if os.path.isdir(sd):
                for n in os.listdir(sd):
                    if n.startswith("agent-") and n.endswith(".jsonl") and n[6:-6] in builders:
                        index[n[6:-6]] = os.path.join(sd, n)
    calls = []  # (context, seconds, output)
    first_edit, peak = [], []
    for aid, path in index.items():
        req_t = None
        cur = None  # [msg id, start, last ts, context, output]
        mx = 0
        fe = None
        last_ctx = 0

        def close():
            if cur and cur[1] is not None:
                calls.append((cur[3], cur[2] - cur[1], cur[4]))

        with open(path) as fh:
            for line in fh:
                try:
                    d = json.loads(line)
                except Exception:
                    continue
                typ = d.get("type")
                if typ == "api-request" and d.get("timestamp"):
                    req_t = ts(d["timestamp"])
                    continue
                if typ != "assistant" or not d.get("timestamp"):
                    continue
                m = d.get("message") or {}
                u = m.get("usage") or {}
                t = ts(d["timestamp"])
                if cur is None or cur[0] != m.get("id"):
                    close()
                    cur = [m.get("id"), req_t, t, ctx_of(u), u.get("output_tokens") or 0]
                    req_t = None
                else:
                    cur[2] = t
                    cur[3] = ctx_of(u) or cur[3]
                    cur[4] = u.get("output_tokens") or cur[4]
                last_ctx = cur[3]
                mx = max(mx, last_ctx)
                if fe is None:
                    for x in m.get("content") or []:
                        if isinstance(x, dict) and x.get("type") == "tool_use" and x.get("name") in ("Edit", "Write", "NotebookEdit"):
                            fe = last_ctx
            close()
        peak.append(mx)
        if fe is not None:
            first_edit.append(fe)
    k = lambda v: f"{v / 1000:.0f}k"
    print(f"builders started {A} to {B}: {len(builders)}; transcripts found: {len(index)}")
    print("| reading | n | median | p90 | max | past 300k | past 340k |")
    print("|---|---|---|---|---|---|---|")
    for name, xs in (("context at first edit", first_edit), ("peak context", peak)):
        print(f"| {name} | {len(xs)} | {k(pct(xs, .5))} | {k(pct(xs, .9))} | {k(max(xs) if xs else 0)} | "
              f"{sum(x > 300_000 for x in xs)} | {sum(x > 340_000 for x in xs)} |")
    bands = collections.defaultdict(list)
    for c, s, o in calls:
        if s <= 0 or s > 1800:
            continue
        bands[min(c // 50_000, 9)].append((s, o))
    total = sum(s for v in bands.values() for s, _ in v)
    print("\n| context band | calls | median s a call | median output tokens | median ms an output token (calls of 200+ out) | share of call-seconds |")
    print("|---|---|---|---|---|---|")
    for b in sorted(bands):
        v = bands[b]
        lab = f"{b * 50}k-{b * 50 + 50}k" if b < 9 else "450k+"
        per = [1000 * s / o for s, o in v if o >= 200]
        print(f"| {lab} | {len(v)} | {pct([s for s, _ in v], .5):.1f} | {pct([o for _, o in v], .5)} | "
              f"{pct(per, .5):.0f} | {100 * sum(s for s, _ in v) / total:.1f}% |")


main()
