# S2771's past cases: `wait.rs`'s rule over the calls of the runner-started builders' transcripts of a window. A message is LONG where its
# calls ran over 300 s (the cache's life). Caught: a long message with a call the rule cuts or refuses before those 300 s are up. Of the
# rest: the calls refused though they would have ended within 240 s of their message's start, and the calls cut that ran past it.
# Run: python3 -I waits.py <from> <to>   (UTC, e.g. 2026-12-28T21:00 2026-12-29T04:30)
import datetime as D, glob, json, os, re, sys

KEPT = re.compile(r'\bmake\b[^|;&\n]*\s(builder-checks|crate-checks|rust-test|builder-done|decide|plan-delta|process-refs|guard-messages|wait-reply)\b|tail --pid')
SHELL = re.compile(r'timeout (\d+)\s')
at = lambda t: D.datetime.fromisoformat(t.replace('Z', '+00:00')).timestamp()


def held(i, spent):
    cmd = i.get('command', '')
    if 'make lint-fix' in cmd or i.get('run_in_background'):
        return None
    given = (i.get('timeout') or 120000) / 1000
    if given <= max(240 - spent, 30):
        return None
    if KEPT.search(cmd):
        return 'cut'
    return 'refused' if any(int(n) > 240 for n in SHELL.findall(cmd)) or (i.get('timeout') and spent >= 60) else None


lo, hi = sys.argv[1], sys.argv[2]
runs = long = caught = short = refused = cut = 0
for f in glob.glob(os.path.expanduser('~/.claude/projects/*/*.jsonl')):
    if os.path.getmtime(f) < at(lo + ':00+00:00'):
        continue
    rows = [json.loads(l) for l in open(f, errors='replace') if l.strip()]
    first = next((r for r in rows if r.get('type') == 'user'), None)
    if not first or 'BUILDER-BRIEF' not in str(first['message']['content'])[:400] or not lo <= first.get('timestamp', '')[:16] <= hi:
        continue
    runs += 1
    done = {c['tool_use_id']: at(r['timestamp']) for r in rows if r.get('type') == 'user' and isinstance(r['message']['content'], list)
            for c in r['message']['content'] if c.get('type') == 'tool_result'}
    messages = {}
    for r in rows:
        if r.get('type') == 'assistant':
            for c in r['message']['content']:
                if c['type'] == 'tool_use' and c['id'] in done:
                    messages.setdefault(r['message']['id'], []).append((at(r['timestamp']), c, done[c['id']]))
    for calls in messages.values():
        start, before, hit = calls[0][0], 0.0, False
        over = max(e for _, _, e in calls) - start > 300
        for s, c, e in calls:
            # a call starts when it is written or when the one before it ends
            begins = max(s, before)
            before = e
            what = held(c['input'], begins - start) if c['name'] == 'Bash' else None
            if what and begins - start < 300:
                hit = True
            if not over and what == 'refused' and e - start <= 240:
                refused += 1
            if not over and what == 'cut' and e - start > 240:
                cut += 1
        long += over
        caught += over and hit
        short += not over
print(f'{runs} builders, {long} long messages, {caught} caught; of {short} others: {refused} calls refused, {cut} cut')
