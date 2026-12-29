# S2644: what `measure-reader` costs in its live looks (the runs the lane starts on looks-read.md), in k of price a figure answered.
# usage: live.py <from utc> [<to utc>], from the root of a tree; the last line is all of them together
import glob, json, os, statistics as st, sys
sys.path.insert(0, 'docs/process/CHECK_AGENT_PINS_ITS_TIER/measurements/2026-12-28/sonnet-5-6')
from price import of
a, b = sys.argv[1], (sys.argv + ['9'])[2]
runs = []
for f in glob.glob(os.path.expanduser('~/.claude/projects/-diagram--worktrees-coordinator/*.jsonl')):
    if 'looks-read.md whole' not in open(f, errors='replace').read(20000): continue
    rows = [json.loads(l) for l in open(f) if l.startswith('{')]
    t = [r['timestamp'] for r in rows if r.get('timestamp')]
    said = [c['text'].count('"stands"') for r in rows if r.get('type') == 'assistant' for c in r['message']['content'] if c.get('type') == 'text']
    if a <= t[0] < b and max(said, default=0): runs.append((t[0], max(said), of(f)))
for t, n, p in sorted(runs): print(t[:19], n, 'figures', round(p), 'k')
if runs:
    n, p = sum(r[1] for r in runs), sum(r[2] for r in runs)
    small = [r for r in runs if r[1] <= 8]
    print(len(runs), 'runs', n, 'figures', round(p / n, 1), 'k a figure; runs of 8 figures or fewer:', len(small),
          round(sum(r[2] for r in small) / max(1, sum(r[1] for r in small)), 1), 'k a figure')
