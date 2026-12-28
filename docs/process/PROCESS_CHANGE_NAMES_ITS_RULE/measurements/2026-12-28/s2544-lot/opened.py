# of the day's reviews that judged a rule (kinds.py's three kinds): how many opened a history page to read it (cat, sed, head or git show of
# a history file, a grep apart), and the price of the calls that did, by the lines S2536's split.py writes
import json, re
n = o = calls = 0; price = 0.0
for l in open('/tmp/standalone-s2536-runs.jsonl'):
    r = json.loads(l)
    if r['who'] != 'spec-fidelity' or not '2026-12-27T16' <= r['t0'] < '2026-12-28T16': continue
    f = r['first'].lower()
    if 'plan review' not in f: continue
    n += 1; hit = 0
    for t0, ctx, out, p, tools in r['seq']:
        for kind, tool, cmd, size, err in tools:
            if re.search(r'\b(cat|sed -n|head|show)\b[^|;]*histor', cmd): hit += 1; calls += 1; price += size / 4 * 2
    o += hit > 0
print(n, 'reviews;', o, 'opened a history;', calls, 'calls; writing what they printed into the context, M', round(price / 1e6, 2))
