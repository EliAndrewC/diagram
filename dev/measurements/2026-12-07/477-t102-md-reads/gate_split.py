#!/usr/bin/env python3
"""477 T102: what a per-crate split of rust/gate/CLAUDE.md would have attached, over the transcripts that got the whole file.

For each -diagram* transcript in the window with a nested_memory attachment of rust/gate/CLAUDE.md: the bytes attached (summed
over its attachments), and the crates under rust/gate/crates/<dir>/ its Read, Edit or Write calls touched. The split's cost for that
transcript is the file's non-table text (the index that stays) plus, per crate touched, that crate's table rows today (the
rows from its `| `<crate>` |` row to the next crate's), each attached once. Bytes are the file as it is in TREE now - a
transcript that got the smaller file earlier in the week is priced at today's size on both sides.

Usage: gate_split.py [SINCE] [UNTIL] [TREE]
"""
import collections, glob, json, os, re, sys

SINCE = sys.argv[1] if len(sys.argv) > 1 else '2026-11-30T00:00:00Z'
UNTIL = sys.argv[2] if len(sys.argv) > 2 else '2026-12-08T00:00:00Z'
TREE = sys.argv[3] if len(sys.argv) > 3 else '/diagram/.worktrees/b2'
HOME = os.path.expanduser('~/.claude/projects')
CRATE = re.compile(r'rust/gate/crates/([\w-]+)/')

rows = collections.Counter()
other = 0
cur = None
with open(os.path.join(TREE, 'rust/gate/CLAUDE.md')) as f:
    for line in f:
        m = re.match(r'^\| `([\w-]+)` \|', line)
        if m:
            cur = m.group(1)
        if line.startswith('|') and cur:
            rows[cur] += len(line.encode())
        else:
            other += len(line.encode())
whole = other + sum(rows.values())

n = 0
attached = 0
split = 0
touched_count = collections.Counter()
for p in glob.glob(HOME + '/-diagram*/**/*.jsonl', recursive=True):
    with open(p, errors='replace') as f:  # streamed: a whole-file read of every transcript took 6.7 GB
        if not any('nested_memory' in line and 'rust/gate/CLAUDE.md' in line for line in f):
            continue
    got = 0
    crates = set()
    inwin = False
    for line in open(p, errors='replace'):
        try:
            r = json.loads(line)
        except ValueError:
            continue
        ts = r.get('timestamp', '')
        if not (SINCE <= ts < UNTIL):
            continue
        inwin = True
        a = r.get('attachment') or {}
        if r.get('type') == 'attachment' and a.get('type') == 'nested_memory' and a.get('path', '').endswith('rust/gate/CLAUDE.md'):
            got += 1
        if r.get('type') == 'assistant':
            for b in (r.get('message') or {}).get('content') or []:
                if isinstance(b, dict) and b.get('type') == 'tool_use' and b.get('name') in ('Read', 'Edit', 'Write'):
                    m = CRATE.search((b.get('input') or {}).get('file_path', ''))
                    if m:
                        crates.add(m.group(1))
    if not inwin or not got:
        continue
    n += 1
    attached += got * whole
    split += got * other + sum(rows.get(c, 0) for c in crates)
    touched_count[len(crates)] += 1

print('rust/gate/CLAUDE.md now %d bytes: index text %d, crate rows %d over %d crates' % (whole, other, sum(rows.values()), len(rows)))
print('transcripts that got it attached: %d' % n)
print('crates touched per transcript (count: transcripts): %s' % dict(sorted(touched_count.items())))
print('attached at today\'s size: %d bytes (~%d tokens)' % (attached, attached / 4))
print('per-crate split would attach: %d bytes (~%d tokens); saved %.1f%%' % (split, split / 4, 100 * (1 - split / attached)))
