"""472 T01 (b): 451 SC-002 - the day's per-task agent table from the event log against a hand join of the transcripts.

Usage: python3 -I handjoin.py <A ISO> <B ISO> <where-time output>...

THE LOG SIDE: the per-agent table `make where-time F= SINCE=A UNTIL=B` prints (task, agent, kind, from, minutes, k tokens in,
k tokens out, ...), every file given.
THE HAND SIDE, from the transcripts alone: every subagent transcript (~/.claude/projects/*/<session>/subagents/agent-<aid>.jsonl)
with an entry in [A, B); its TASK from its meta.json `description` (`<feature> T<n>` or a bare `T<n>`; the dispatch's own words,
not the log's mark); its MINUTES the span of its timestamps inside [A, B) less each gap from an assistant entry with no tool call (its turn
ended: it stopped, waiting on a notification or a message) to the next user entry; its TOKENS IN the sum over its distinct messages of
the last `message` iteration's input + cache read + cache creation (the advisor's iterations left out, as the log does), its
TOKENS OUT the same messages' output_tokens.
Compared per task present on both sides and over all: agents, minutes, k tokens in, k tokens out, each within a tenth (SC-002's
bar, a GUESS); and per agent, which side lacks it.
"""
import collections, json, os, re, sys
from datetime import datetime, timezone


def ts(t):
    base = datetime.strptime(t[:19], "%Y-%m-%dT%H:%M:%S").replace(tzinfo=timezone.utc).timestamp()
    frac = t[19:].rstrip("Z")
    return base + (float("0" + frac) if frac.startswith(".") else 0.0)


def log_side(paths):
    agents = {}
    for p in paths:
        on = False
        for line in open(p):
            if line.startswith("| task | agent | kind |"):
                on = True
                continue
            if on:
                if not line.startswith("|"):
                    on = False
                    continue
                c = [x.strip() for x in line.strip().strip("|").split("|")]
                if c[0].startswith("---") or len(c) < 7:
                    continue
                agents[c[1]] = dict(task=c[0], kind=c[2], minutes=float(c[4]), tin=float(c[5] if c[5] != "-" else 0),
                                    tout=float(c[6] if c[6] != "-" else 0), src=os.path.basename(p))
    return agents


def hand_side(A, B, aids_wanted):
    a, b = ts(A), ts(B)
    out = {}
    root = os.path.expanduser("~/.claude/projects")
    for proj in os.listdir(root):
        pp = os.path.join(root, proj)
        if not os.path.isdir(pp):
            continue
        for sess in os.listdir(pp):
            sd = os.path.join(pp, sess, "subagents")
            if not os.path.isdir(sd):
                continue
            for n in os.listdir(sd):
                if not (n.startswith("agent-") and n.endswith(".jsonl")):
                    continue
                path = os.path.join(sd, n)
                if os.path.getmtime(path) < a:
                    continue
                aid = n[6:-6]
                try:
                    meta = json.load(open(path[:-6] + ".meta.json"))
                except Exception:
                    meta = {}
                first = last = None
                msgs = {}
                stopped_at = None  # the time of an assistant entry with no tool call: the agent's turn ended
                gaps = 0.0
                with open(path) as fh:
                    for line in fh:
                        try:
                            d = json.loads(line)
                        except Exception:
                            continue
                        t = d.get("timestamp")
                        if not t:
                            continue
                        x = ts(t)
                        if x < a or x >= b:
                            continue
                        first = x if first is None else min(first, x)
                        last = x if last is None else max(last, x)
                        if d.get("type") == "user" and stopped_at is not None:
                            gaps += max(0.0, x - stopped_at)
                        if d.get("type") in ("user", "assistant"):
                            stopped_at = None
                        if d.get("type") == "assistant":
                            m = d.get("message") or {}
                            if not any(isinstance(c, dict) and c.get("type") == "tool_use" for c in (m.get("content") or [])):
                                stopped_at = x
                            u = m.get("usage") or {}
                            its = [i for i in (u.get("iterations") or []) if i.get("type") == "message"]
                            src = its[-1] if its else u
                            msgs[m.get("id")] = ((src.get("input_tokens") or 0) + (src.get("cache_read_input_tokens") or 0)
                                                 + (src.get("cache_creation_input_tokens") or 0), src.get("output_tokens") or 0)
                if first is None:
                    continue
                desc = meta.get("description") or ""
                m = re.search(r"\b(4\d\d)[ -]T(\d+)\b", desc) or re.search(r"\bT(\d+)\b", desc)
                feat = m.group(1) if m and m.lastindex == 2 else None
                task = "T" + (m.group(2) if m and m.lastindex == 2 else m.group(1)) if m else "-"
                out[aid] = dict(task=task, feat=feat, kind=meta.get("agentType", "?"), minutes=(last - first - gaps) / 60,
                                tin=sum(v[0] for v in msgs.values()) / 1000, tout=sum(v[1] for v in msgs.values()) / 1000,
                                desc=desc[:70])
    return out


def main():
    A, B = sys.argv[1:3]
    log = log_side(sys.argv[3:])
    hand = hand_side(A, B, set(log))
    both = [x for x in log if x in hand]
    only_log = [x for x in log if x not in hand]
    only_hand = [x for x in hand if x not in log and hand[x]["feat"] in ("451", "449")]
    print(f"agents in the log's table: {len(log)}; transcripts in the window: {len(hand)}; joined: {len(both)}; "
          f"log only: {len(only_log)}; transcripts naming 451/449 that the log lacks: {len(only_hand)}")
    same_task = sum(1 for x in both if hand[x]["task"] == log[x]["task"])
    no_task = sum(1 for x in both if hand[x]["task"] == "-")
    print(f"of the joined, the transcript's own description names the log's task: {same_task}; names no task: {no_task}; "
          f"names another: {len(both) - same_task - no_task}")
    # per task, the log's attribution vs the description's, on the agents both sides hold
    cols = ("minutes", "tin", "tout")
    per_log = collections.defaultdict(lambda: collections.Counter())
    per_hand = collections.defaultdict(lambda: collections.Counter())
    for x in both:
        L, H = log[x], hand[x]
        key_l = (L["src"], L["task"])
        per_log[key_l]["agents"] += 1
        for c in cols:
            per_log[key_l][c] += L[c]
        ht = H["task"] if H["task"] != "-" else L["task"]  # an undescribed agent (a defined check) takes the log's task
        key_h = (L["src"], ht)
        per_hand[key_h]["agents"] += 1
        for c in cols:
            per_hand[key_h][c] += H[c]
    keys = sorted(set(per_log) | set(per_hand))
    within = collections.Counter()
    tot = collections.Counter()
    print("\n| where-time | task | agents log/hand | minutes log/hand | k in log/hand | k out log/hand | all four within 10% |")
    print("|---|---|---|---|---|---|---|")
    for k in keys:
        L, H = per_log.get(k, collections.Counter()), per_hand.get(k, collections.Counter())
        ok = True
        for c in ("agents",) + cols:
            lv, hv = L[c], H[c]
            good = abs(lv - hv) <= 0.1 * max(lv, hv, 1e-9) or abs(lv - hv) < 1
            within[c] += good
            ok &= good
        tot["tasks"] += 1
        tot["ok"] += ok
        print(f"| {k[0]} | {k[1]} | {L['agents']}/{H['agents']} | {L['minutes']:.0f}/{H['minutes']:.0f} | "
              f"{L['tin']:.0f}/{H['tin']:.0f} | {L['tout']:.1f}/{H['tout']:.1f} | {'yes' if ok else 'NO'} |")
    print(f"\ntask rows: {tot['tasks']}; all four buckets within a tenth: {tot['ok']}; per bucket within: {dict(within)}")
    sums = {c: (sum(v[c] for v in per_log.values()), sum(v[c] for v in per_hand.values())) for c in ("agents",) + cols}
    print("totals (log, hand):", {c: (round(a, 1), round(b, 1)) for c, (a, b) in sums.items()})
    # per-agent minute and token agreement (the reading itself, independent of attribution)
    agree = collections.Counter()
    for x in both:
        for c in cols:
            lv, hv = log[x][c], hand[x][c]
            agree[c] += abs(lv - hv) <= 0.1 * max(lv, hv, 1e-9) or abs(lv - hv) < 1
    print(f"per agent, within a tenth: {dict(agree)} of {len(both)}")
    print("log only (first 10):", [(x, log[x]["task"], log[x]["kind"]) for x in only_log[:10]])
    print("transcripts only (first 10):", [(x, hand[x]["task"], hand[x]["kind"], hand[x]["desc"]) for x in only_hand[:10]])


main()
