#!/usr/bin/env python3
# S1048: the API calls the call-wide bar's refusals cost. A call is WASTED when every result it got back was a refusal: the next
# call reads the whole context again for nothing. Its cost is that next call's context. Usage: python3 -I wasted.py sessions.jsonl
import json, os, re, sys

ROOT = os.path.expanduser("~/.claude/projects")
SUM = re.compile(r"a builder's call reads at most [\d,]+ bytes of files, all its reads together; this one reads (\d+)")
n = refusals = wasted = cost = small = small_cost = rules = rules_cost = spent = 0
for line in open(sys.argv[1]):
    s = json.loads(line)
    p = os.path.join(ROOT, s["file"])
    if s["start"] < "2026-12-22T22:00" or not os.path.exists(p):
        continue
    n += 1
    ids, of, ctx, got, bad, asked, rule = [], {}, {}, {}, {}, {}, {}
    for row in open(p, encoding="utf-8", errors="replace"):
        try:
            r = json.loads(row)
        except ValueError:
            continue
        m = r.get("message") or {}
        c = m.get("content")
        if r.get("type") == "assistant":
            i = m.get("id")
            if i not in ctx:
                ids.append(i)
            u = m.get("usage") or {}
            ctx[i] = u.get("input_tokens", 0) + u.get("cache_creation_input_tokens", 0) + u.get("cache_read_input_tokens", 0)
            of.update({b["id"]: i for b in c or [] if b.get("type") == "tool_use"})
        elif r.get("type") == "user" and isinstance(c, list):
            for b in c:
                i = of.get(b.get("tool_use_id")) if b.get("type") == "tool_result" else None
                if i is None:
                    continue
                got[i] = got.get(i, 0) + 1
                hit = SUM.search(json.dumps(b.get("content")))
                if hit and b.get("is_error"):
                    bad[i] = bad.get(i, 0) + 1
                    asked[i] = max(asked.get(i, 0), int(hit[1]))
                    rule[i] = "builder/common-end" in json.dumps(b.get("content"))
    spent += sum(ctx.values())
    refusals += sum(bad.values())
    for a, b in zip(ids, ids[1:]):
        if bad.get(a) and bad[a] == got[a]:
            wasted, cost = wasted + 1, cost + ctx[b]
            if asked[a] <= 12_000:
                small, small_cost = small + 1, small_cost + ctx[b]
            if rule[a]:
                rules, rules_cost = rules + 1, rules_cost + ctx[b]
print(f"{n} sessions, input tokens spent {spent:,}; refusals {refusals}")
for t, k, v in (("calls that returned refusals alone", wasted, cost), ("of them asking at most 12,000 bytes", small, small_cost), ("of them naming common-end.md", rules, rules_cost)):
    print(f"{t}: {k}, the next call's context {v:,} ({v / spent:.2%})")
