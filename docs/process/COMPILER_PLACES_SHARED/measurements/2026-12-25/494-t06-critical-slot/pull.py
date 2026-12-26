# usage: python3 -I pull.py - the Phase lines (the check tree's, and every tree's) and the critical holds the other three read, cut
# from the usage log and the slots' marks to /tmp/494-t06-*
import glob, json, os
G = '/diagram/.git/'
S = ('build', 'tool-build', 'lint', 'check', 'cover-build', 'guard-cases', 'prewarm', 'test', 'slot-wait', 'slot-small')
with open('/tmp/494-t06-check.jsonl', 'w') as tier, open('/tmp/494-t06-spans.jsonl', 'w') as spans:
    for f in glob.glob(G + 'l7r-events/*.jsonl'):
        for l in open(f, errors='replace'):
            if '"Phase"' not in l or '"t0":"2026-12-' not in l:
                continue
            try:
                d = json.loads(l)
            except Exception:
                continue
            if d.get('t0', '') < '2026-12-10':
                continue
            if d.get('clone') == '/diagram/.worktrees/check':
                tier.write(l)
            if d['t0'] >= '2026-12-16T06' and d.get('step') in S:
                spans.write(json.dumps({k: d.get(k) for k in ('step', 't0', 't1', 'make', 'clone')}) + '\n')
H = os.path.expanduser('~/.cache/l7r-build-slots/')
with open('/tmp/494-t06-crit.jsonl', 'w') as out:
    for f in (H + 'holds.1.jsonl', H + 'holds.jsonl'):
        out.writelines(l for l in open(f) if '"slot":"critical' in l)
