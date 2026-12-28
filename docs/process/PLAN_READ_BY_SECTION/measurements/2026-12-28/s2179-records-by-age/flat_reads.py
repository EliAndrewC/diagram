# Calls that named a flat plan-done.md or tasks-done.md of a feature S2179 cut, in any session kept.
import json, re
n = b = tot = big = 0; sess = set(); first = last = ''
for l in open('sessions.jsonl'):
    s = json.loads(l); tot += 1
    for e in s['ev']:
        if not isinstance(e, dict): continue
        if e['t0']: first = min(first or e['t0'], e['t0']); last = max(last, e['t0'])
        for t in e['tools']:
            if re.search(r'(470|462|405|385|463|467|479|474|472|374|471|465|443|454|475|469|426|358|415|417|444)-[a-z0-9-]*/(plan|tasks)-done\.md', t[1]):
                n += 1; b += t[4][0]; big += t[4][0] > 20000; sess.add(s['f'])
print('sessions %d, %s to %s; calls %d in %d sessions, %d bytes returned, %d calls over 20,000 bytes' % (tot, first, last, n, len(sess), b, big))
