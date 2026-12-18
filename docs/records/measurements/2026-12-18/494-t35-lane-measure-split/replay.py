# 494 T35: the commits since 2026-12-04 replayed over the crates before and after the split - the lines of lane and measure a commit
# recompiles (each crate it edits and each of these crates built on one it edits).
# usage: replay.py <repo> <base rev> <map.json: old path -> new path>
import collections, json, os, subprocess, sys
repo, base, path = sys.argv[1:4]
git = lambda *a: subprocess.run(['git', '-C', repo, *a], capture_output=True, text=True, check=True).stdout
new_of = json.load(open(path))
C = 'rust/gate/crates/'
DEPS = {  # what each crate names of these, from its manifest
    'lane_base': [], 'lane_dispatch': ['lane_base'], 'lane_watch': ['lane_base', 'lane_dispatch'],
    'lane_tier': ['lane_base', 'lane_dispatch'], 'lane_batch': ['lane_base', 'lane_dispatch', 'lane_tier'],
    'lane_runner': ['lane_base', 'lane_batch', 'lane_dispatch', 'lane_tier'],
    'lane': ['lane_base', 'lane_dispatch', 'lane_watch', 'lane_tier', 'lane_batch', 'lane_runner'],
    'measure_lane': [], 'measure_session': [], 'measure': ['measure_lane', 'measure_session']}
size = collections.Counter()
for d, _, fs in ((d, s, f) for c in DEPS for d, s, f in os.walk(f'{repo}/{C}{c}/src')):
    crate = os.path.relpath(d, f'{repo}/{C}').split('/')[0]
    size[crate] += sum(open(f'{d}/{f}').read().count('\n') for f in fs if f.endswith('.rs'))
old = {'lane': sum(v for k, v in size.items() if k.startswith('lane')), 'measure': sum(v for k, v in size.items() if k.startswith('measure'))}
def above(crates):
    got = set(crates)
    while True:
        more = {c for c, ds in DEPS.items() if set(ds) & got} - got
        if not more: return got
        got |= more
rows = []
for block in git('log', '--no-merges', '--since=2026-12-04', '--format=%x00%h', '--name-only', base, '--', C + 'lane', C + 'measure').split('\0')[1:]:
    files = [f for f in block.split('\n')[1:] if f.startswith((C + 'lane/src', C + 'measure/src')) and f.endswith('.rs')]
    now = {new_of[f].split('/')[3] for f in files if f in new_of} & set(DEPS)
    if not now: continue
    was = {f.split('/')[3] for f in files if f in new_of}
    top = above(now)
    rows.append((sum(old[c] for c in was), sum(size[c] for c in top), len(top), max(size[c] for c in top)))
for c in DEPS: print(f'{c}\t{size[c]} lines')
n = len(rows); mean = lambda i: sum(r[i] for r in rows) / n
print(f'{n} commits: mean lines recompiled {mean(0):.0f} before, {mean(1):.0f} after; mean crates after {mean(2):.1f}; mean largest crate after {mean(3):.0f}')
for t in (20000, 40000): print(f'at most {t} lines: {sum(r[0] <= t for r in rows)} before, {sum(r[1] <= t for r in rows)} after')
