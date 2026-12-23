# Each WebFetch the archive-first guard refused, from the session transcripts under ~/.claude/projects/-diagram*:
# did the same actor (a transcript is one actor) fetch that URL again, and did it name the archived text in another call?
# A call is counted once by its id. A refusal takes its record's time, else the latest time written before it in the file.
# usage: python3 -I refetch.py [<UTC time the last-50-tasks window opens>]
import glob, json, os, sys
MARK = 'The source archive already holds this page'
rows = []
for p in glob.glob(os.path.expanduser('~/.claude/projects') + '/-diagram*/**/*.jsonl', recursive=True):
    try:
        with open(p, 'rb') as f:
            if not any(MARK.encode() in line for line in f):
                continue
        raw = open(p, 'rb')
    except FileNotFoundError:  # swept while this ran
        continue
    urls, order, refused, other, last = {}, [], {}, [], ''
    for line in raw:
        try:
            r = json.loads(line)
        except ValueError:
            continue
        last = r.get('timestamp') or last
        c = (r.get('message') or {}).get('content')
        for b in c if isinstance(c, list) else []:
            if not isinstance(b, dict):
                continue
            if b.get('type') == 'tool_use':
                if b.get('name') != 'WebFetch':
                    other.append(json.dumps(b.get('input')))
                elif b['id'] not in urls:
                    urls[b['id']] = b['input'].get('url')
                    order.append(b['id'])
            elif b.get('type') == 'tool_result' and b.get('tool_use_id') in urls and b.get('is_error'):
                t = json.dumps(b.get('content'))
                if MARK in t:
                    refused.setdefault(b['tool_use_id'], (last, t))
    for i, (when, t) in refused.items():
        later = order[order.index(i) + 1:]
        path = next((w for w in t.replace('\\n', ' ').split() if w.endswith('text.txt')), '')
        cap = '/'.join(path.split('/')[-3:-1])
        rows.append((when, p, any(urls[j] == urls[i] for j in later), bool(cap) and any(cap in o for o in other)))


def say(name, rs):
    again = [r for r in rs if r[2]]
    print(f'{name}: {len(rs)} refused fetches by {len({r[1] for r in rs})} actors; {len(again)} fetched again, by '
          f'{len({r[1] for r in again})} actors; {sum(r[3] for r in rs)} with the archived text named in another call; '
          f'{sum(not r[2] and not r[3] for r in rs)} with neither')


times = sorted(r[0] for r in rows if r[0])
print(f'dated {len(times)} of {len(rows)}: {times[0]} to {times[-1]}')
say('all', rows)
if len(sys.argv) > 1:
    say(f'since {sys.argv[1]}', [r for r in rows if r[0] >= sys.argv[1]])
