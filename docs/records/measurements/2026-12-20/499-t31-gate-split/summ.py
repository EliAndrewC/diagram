import json, collections
import os
rows = json.load(open(os.path.dirname(os.path.abspath(__file__)) + '/rows.json'))
c = collections.Counter((r['tree'][:1] if r['tree'].startswith('b') else r['tree'], r['out']) for r in rows)
print(sorted(c.items()))
for r in rows:
    if r['out'] in ('built', 'failed'):
        print(r['iso'][11:19], r['tree'], r['out'], r['make'], r['secs'], r.get('task') or r.get('commit', '')[:10], 'known' if r['known'] else '?', len(r['changed'] or []) if r['changed'] is not None else '-', r['need'], r['cut_build'], r['wired_build'], r.get('cut_secs_after'), r.get('wired_secs_after'))
