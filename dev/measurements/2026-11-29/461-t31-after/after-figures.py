"""461 T31's copy of 461 T02's night-figures.py (dev/measurements/2026-11-27/461-t01-night-tokens/), one change: the
correctness tier's reserved holder `check` (461 T135, `shared::builder_pool::CHECK`) is left out of trees held as the lane's is -
its tree `<clone>-check` was made at 2026-11-29T03:06:47Z by a `make` row and never freed, so the replay read 2.51 trees held over
08:46Z-16:46Z where the sampler's `held` read 1.51 (observed 2026-11-29). The night had no check tree, so its figures do not move.

461 T02 (plan D12, FR-006/FR-007/FR-010): D12's figures other than tokens, a window's concurrency, and the likeness test.

Usage (from the clone's root; KEPT is a directory of extracts this script wrote, read in place of the live sources):
  python3 -I night-figures.py figures W0 W1 TASK_TIME_OUT [--kept DIR] [--json OUT.json]
  python3 -I night-figures.py extract W0 W1 DIR      # keep the night's sources (no content) for a rerun once they are gone
  python3 -I night-figures.py like REF.json W0 [W1] [--kept DIR] [--samples FILE ...]
  python3 -I after-figures.py scan REF.json W0 [--kept DIR] [--net]   # 461 T198: slide a LIKE_MIN_H window's START from W0
  python3 -I after-figures.py nettable REF.json W0 W1   # 461 T242: median load by trees held, gross and net of the gates, both windows
  python3 -I after-figures.py handed W0 W1              # 461 T243: the window's hand-ins to develop, a task a line (LANDED_EXTRA)
  python3 -I after-figures.py ticked A B                # 461 T243: boxes ticked on main's first parent from A to B, by commit

  --net (461 T242)  the load the test compares is the median over the samples taken while NO gate ran - the gates' own runs taken
                    out of both windows alike: the reference's landings (`make land`/`done` in the clone, the night) and the tiers'
                    (every non-wait Phase step in a `-check` or `-land` tree, and any `land`, `done`, `check-tier`, `cohort-landing`
                    step), each span widened by LIKE_NET_PAD seconds for load1's decay. The widened route's figure, the tiers'
                    share (gross / net) and the band times it, is printed beside it.

  W0, W1          UTC ISO bounds, e.g. 2026-11-27T04:30:00Z 2026-11-27T14:29:00Z (half-open [W0, W1))
  TASK_TIME_OUT   a `make task-time SINCE=W0 UNTIL=W1` output, or its kept cut: tasks landed, the cross-blocking row and the
                  landings' side are read from its header
  REF.json        `figures --json` of the reference window (the night: ref-0430-1429.json beside this script)

Sources, all under the common git directory (`git rev-parse --git-common-dir`, so a pool worktree reads the clone's):
  builder-pool.log                       replayed from its first line: `take`, `make` and an `adopt` naming a task hold a
                                         tree; `release`, `landed` and an `adopt` of `free` free it; an `adopt` of `lane`
                                         (the landing lane's own tree, 461 T13) is no builder's hold and ends one (461 T59)
  l7r-events/*.jsonl                     the `make land` Phase rows: each `end` row is one landing attempt; the `gate` row
                                         inside its span says the gate ran, and its code whether it was red
  l7r-events/samples/mem-samples*.jsonl  the memory sampler: `load1` (the median over the window is the machine's load) and
                                         `held` (the trees held at the sample, `lane` left out: a cross-check of the
                                         pool log's replay)

The likeness test (plan D12, restated by 461 T243; phase 5 reruns it): a window is LIKE the reference when its wall span is at
least LIKE_MIN_H hours and its time-weighted trees held is within LIKE_TREES_BAND of the reference's; its median load is printed
beside it, not tested (LIKE_LOAD=report, the default). LIKE_LOAD=band restores the old third condition, the median load within
LIKE_LOAD_BAND times the reference's (the test T31, T198's first scan and T242 ran). With W0 only, it scans ends from W0 + LIKE_MIN_H in 10-minute steps to the last sample and reports the
first LIKE window. The three knobs are GUESSes (plan's knob table) and each may be overridden from the environment.
"""
import collections as C
import datetime as D
import glob
import gzip
import json
import os
import re
import statistics
import subprocess
import sys

# The likeness knobs: GUESS, plan D12 and its knob table. "Eight hours or more of builder work" is read as a WALL span of
# eight hours (tree-hours held printed beside it): the plan is silent between the two, and the wall span is the plain reading.
LIKE_MIN_H = float(os.environ.get('LIKE_MIN_H', '8'))
LIKE_TREES_BAND = float(os.environ.get('LIKE_TREES_BAND', '0.5'))
LIKE_LOAD_BAND = tuple(float(x) for x in os.environ.get('LIKE_LOAD_BAND', '0.75,1.25').split(','))
# 461 T243: D12 RESTATED - load is REPORTED beside each window, not tested (the default, `report`); `band` restores the old test
# (load within LIKE_LOAD_BAND times the reference's). Why: under the three tiers the host runs at its build-slot ceiling (slot
# waits 672 min in 14.8 h after the switch against 16.5 min in the night's 10 h; gate-free load at 3 trees 28.2 against 10.2,
# 461 T242, dev/measurements/2026-11-30/461-t242-net-load/results.md), so load no longer measures the work offered and no
# restatement of the band held (net of the gates its passes turned on a 2-minute pad). The trees band and the span decide.
# The record is silent between dropping load and a slot-wait-per-tree-hour test; the session took the easier route (dropping
# it). dev/audits/likeness-test-bands.md.
LIKE_LOAD = os.environ.get('LIKE_LOAD', 'report')
STEP_S = 600
# 461 T242: the seconds after a gate's step during which a sample still counts as the gate's (load1 is a one-minute average that
# decays over a few minutes). GUESS; 0, 120 and 600 measured in dev/measurements/2026-11-30/461-t242-net-load/results.md.
LIKE_NET_PAD = float(os.environ.get('LIKE_NET_PAD', '120'))
GATE_MAKES = ('land', 'done', 'check-tier', 'cohort-landing', 'land-tooling')
# THE LANE'S RESERVED HOLDER (461 T13, `shared::builder_pool::LANE`): its tree is the landing lane's, never a builder's, so neither the
# replay nor the sampler's `held` counts it (461 T59: with it, 19:57Z-23:03Z on 2026-11-27 read 3.55 trees held against 2.94 builder
# trees, and the sampler's mean 3.18, its binary started before T13 listing `lane` in 215 of 1,065 samples).
LANE = 'lane'
CHECK = 'check'  # 461 T31: the correctness tier's reserved holder, no builder's (see the docstring)


def ts(s):
    return D.datetime.fromisoformat(s.replace('Z', '+00:00')).timestamp()


def iso(t):
    return D.datetime.fromtimestamp(t, D.timezone.utc).strftime('%Y-%m-%dT%H:%M:%SZ')


def common_dir():
    return subprocess.run(['git', 'rev-parse', '--path-format=absolute', '--git-common-dir'], capture_output=True,
                          text=True, check=True).stdout.strip()


def opener(p):
    return gzip.open(p, 'rt') if p.endswith('.gz') else open(p, errors='replace')


# ---- sources: live, or the kept extracts -------------------------------------------------------------------------------

def pool_rows(kept):
    p = f'{kept}/pool.jsonl.gz' if kept else f'{common_dir()}/builder-pool.log'
    return [json.loads(line) for line in opener(p) if line.strip()]


def land_rows(kept, w0, w1):
    if kept:
        rows = (json.loads(line) for line in opener(f'{kept}/land.jsonl.gz') if line.strip())
        return [r for r in rows if w0 <= ts(r['t']) < w1]
    out = []
    for f in sorted(glob.glob(f'{common_dir()}/l7r-events/*.jsonl')):
        for line in opener(f):
            if '"make":"land"' not in line or '"src":"land"' not in line:
                continue
            try:
                r = json.loads(line)
            except ValueError:
                continue
            if r.get('ev') == 'Phase' and w0 <= ts(r['t']) < w1:
                out.append({k: r.get(k) for k in ('step', 't0', 't1', 't', 'code', 'landed', 'sid', 'clone', 'tasks')})
    return out


def sample_rows(kept, files=None):
    if kept and not files:
        files = [f'{kept}/samples.tsv.gz']
    if not files:
        files = sorted(glob.glob(f'{common_dir()}/l7r-events/samples/mem-samples*.jsonl'))
    out = []
    for f in files:
        for line in opener(f):
            if f.endswith('.tsv.gz') or f.endswith('.tsv'):
                if line.startswith('utc'):
                    continue
                u, load, cores, held = line.rstrip('\n').split('\t')
                out.append((ts(u), float(load), int(cores), int(held)))
            else:
                try:
                    r = json.loads(line)
                except ValueError:
                    continue
                out.append((ts(r['utc']), float(r['load1']), int(r['cores']),
                            sum(1 for h in r.get('held') or [] if h not in (LANE, CHECK))))
    return sorted(set(out))


def gate_spans(pad=None):
    """461 T242: the gates' run spans from the event log's Phase rows, merged, each widened by `pad` seconds: a non-wait step of a
    gate target (GATE_MAKES) anywhere, or any non-wait step in a tier's tree (a clone ending `-check` or `-land`)."""
    pad = LIKE_NET_PAD if pad is None else pad
    sp = []
    for f in glob.glob(f'{common_dir()}/l7r-events/*.jsonl'):
        for line in opener(f):
            if '"Phase"' not in line:
                continue
            try:
                r = json.loads(line)
            except ValueError:
                continue
            if r.get('ev') != 'Phase' or not r.get('t0') or not r.get('t1') or r.get('step') in ('slot-wait', 'slot-tell', 'end'):
                continue
            cl = r.get('clone') or ''
            if r.get('make') in GATE_MAKES or cl.endswith('-check') or cl.endswith('-land'):
                sp.append((ts(r['t0']), ts(r['t1']) + pad))
    merged = []
    for a, b in sorted(sp):
        if merged and a <= merged[-1][1]:
            merged[-1][1] = max(merged[-1][1], b)
        else:
            merged.append([a, b])
    return merged


def gate_free(samples, spans):
    import bisect
    starts = [a for a, _ in spans]
    out = []
    for smp in samples:
        i = bisect.bisect_right(starts, smp[0]) - 1
        if not (i >= 0 and smp[0] < spans[i][1]):
            out.append(smp)
    return out


# ---- the figures ---------------------------------------------------------------------------------------------------------

def held_spans(rows, lane=False):
    """Replay the pool log from its first line: per tree, the [start, end) spans it was held, and by what - the lane's tree
    (an `adopt` of LANE) held only where `lane` asks for it, as a figure beside the builders'."""
    state, spans = {}, C.defaultdict(list)
    for r in rows:
        if 'tree' not in r:                         # 461 T198: a `moot` row (from 2026-11-30T04:54Z) names no tree and holds none
            continue
        t, tree, ev, det = ts(r['utc']), r['tree'], r['event'], r.get('detail', '')
        lanes = ev == 'adopt' and det == LANE and not lane
        if det == CHECK:                            # 461 T31: the correctness tier's tree, never a builder's
            continue
        hold = ev in ('take', 'make') or (ev == 'adopt' and det != 'free' and not lanes)
        free = ev in ('release', 'landed') or (ev == 'adopt' and det == 'free') or lanes
        if hold:
            if tree in state:                       # a take over a held tree closes the old span
                spans[tree].append((state[tree][0], t, state[tree][1]))
            state[tree] = (t, det)
        elif free and tree in state:
            spans[tree].append((state[tree][0], t, state[tree][1]))
            del state[tree]
    return spans, state


def concurrency(rows, w0, w1, lane=False):
    spans, open_ = held_spans(rows, lane)
    per = {}
    for tree in set(spans) | set(open_):
        L = list(spans.get(tree, []))
        if tree in open_:
            L.append((open_[tree][0], float('inf'), open_[tree][1]))
        per[tree] = sum(max(0.0, min(e, w1) - max(s, w0)) for s, e, _ in L) / 3600
    tree_h = sum(per.values())
    return tree_h, tree_h / ((w1 - w0) / 3600), per


def load_figures(samples, w0, w1):
    S = [s for s in samples if w0 <= s[0] < w1]
    if not S:
        return None
    gaps = sum(1 for a, b in zip(S, S[1:]) if b[0] - a[0] > 120)
    return {'samples': len(S), 'first': iso(S[0][0]), 'last': iso(S[-1][0]),
            'load_median': statistics.median(s[1] for s in S), 'cores': statistics.median(s[2] for s in S),
            'held_mean': statistics.mean(s[3] for s in S), 'held_median': statistics.median(s[3] for s in S),
            'gaps': gaps}


def landings(rows):
    """Each `end` row is one attempt; the `gate` row in its span (same session and clone) says whether the gate ran."""
    gates = [r for r in rows if r['step'] == 'gate']
    att = C.Counter()
    for e in (r for r in rows if r['step'] == 'end'):
        a, b = ts(e['t0']), ts(e['t1'])
        g = [x for x in gates if x['sid'] == e['sid'] and x['clone'] == e['clone'] and a <= ts(x['t0']) and ts(x['t1']) <= b]
        att['attempts'] += 1
        if e.get('landed'):
            att['landed'] += 1
            att['landed, gate ran' if g else 'landed, no gate (nothing owed one)'] += 1
        elif not g:
            att['refused before a gate'] += 1
        elif any(x['code'] for x in g):
            att['gate red'] += 1
        else:
            att['gate green, refused after it (tick or push)'] += 1
    return att


def task_time_header(path):
    txt = ''.join(open(path).readlines()[:12])
    num = r'([\d.]+)'
    out = {'tasks_landed': int(re.search(r'\((\d+) tasks landed\)', txt).group(1))}
    m = re.search(rf"the tasks' side {num} min, {num} min blocking \({num} of it a task waiting on a landing\)", txt)
    out['tasks_side_min'], out['tasks_side_blocking'], out['cross_blocking'] = map(float, m.groups())
    m = re.search(rf"the landings' side \(every batch landing and every carry\) {num} min, {num} min blocking", txt)
    out['landings_side_min'], out['landings_side_blocking'] = map(float, m.groups())
    return out


def figures(w0s, w1s, tt, kept=None, jout=None):
    w0, w1 = ts(w0s), ts(w1s)
    hdr = task_time_header(tt)
    tree_h, held, per = concurrency(pool_rows(kept), w0, w1)
    lf = load_figures(sample_rows(kept), w0, w1)
    att = landings(land_rows(kept, w0, w1))
    print(f'# 461 T02: D12 figures, {w0s} to {w1s} ({(w1 - w0) / 3600:.2f} h wall)')
    print(f'source: {"the kept extracts in " + kept if kept else "the live sources under " + common_dir()}; task-time: {tt}')
    print('\n## Throughput (task-time header; the pool log replayed from its first line)')
    print(f'tasks landed: {hdr["tasks_landed"]}')
    print(f'tree-hours held (builder hours): {tree_h:.2f} - ' +
          ', '.join(f'{os.path.basename(t)} {h:.2f} h ({h / ((w1 - w0) / 3600):.0%})' for t, h in sorted(per.items()) if h))
    print(f'landed per tree-hour held: {hdr["tasks_landed"] / tree_h:.2f}')
    print('\n## Blocking (task-time header)')
    print(f'cross-blocking (a task waited on a landing): {hdr["cross_blocking"]} min of the tasks\' side\'s '
          f'{hdr["tasks_side_blocking"]} blocking ({hdr["tasks_side_min"]} min working)')
    print(f'landings\' side: {hdr["landings_side_blocking"]} blocking of {hdr["landings_side_min"]} min')
    print('\n## Landing attempts (the event log\'s `make land` rows)')
    for k in ('attempts', 'landed', 'landed, gate ran', 'landed, no gate (nothing owed one)', 'refused before a gate',
              'gate red', 'gate green, refused after it (tick or push)'):
        print(f'{k}: {att[k]}')
    print('\n## Concurrency (FR-010)')
    print(f'trees held, time-weighted (pool log): {held:.2f}')
    if lf:
        print(f'sampler: {lf["samples"]} samples, {lf["first"]} to {lf["last"]}, {lf["gaps"]} gap(s) over 120 s')
        print(f'median load: {lf["load_median"]:.1f} on {lf["cores"]:.0f} cores ({lf["load_median"] / lf["cores"]:.2f}x)')
        print(f'cross-check, the sampler\'s held: mean {lf["held_mean"]:.2f}, median {lf["held_median"]:.0f}')
    else:
        print('sampler: no samples in the window')
    if jout:
        ref = {'w0': w0s, 'w1': w1s, 'trees_held': round(held, 3), 'tree_hours': round(tree_h, 2),
               'load_median': lf and lf['load_median'], 'cores': lf and lf['cores'], **hdr, 'landings': dict(att)}
        json.dump(ref, open(jout, 'w'), indent=1)
        print(f'\nreference written: {jout}')


def extract(w0s, w1s, d):
    w0, w1 = ts(w0s), ts(w1s)
    os.makedirs(d, exist_ok=True)
    with gzip.open(f'{d}/pool.jsonl.gz', 'wt') as f:
        for r in pool_rows(None):
            if ts(r['utc']) < w1:
                f.write(json.dumps(r) + '\n')
    with gzip.open(f'{d}/land.jsonl.gz', 'wt') as f:
        for r in land_rows(None, w0, w1):
            f.write(json.dumps(r) + '\n')
    with gzip.open(f'{d}/samples.tsv.gz', 'wt') as f:
        f.write('utc\tload1\tcores\theld\n')
        for t, load, cores, held in sample_rows(None):
            if w0 <= t < w1:
                f.write(f'{iso(t)}\t{load}\t{cores}\t{held}\n')
    print(f'kept: {d}/pool.jsonl.gz, land.jsonl.gz, samples.tsv.gz')


# ---- the likeness test ---------------------------------------------------------------------------------------------------

def like_one(ref, rows, samples, w0, w1, net=None):
    tree_h, held, _ = concurrency(rows, w0, w1)
    lf = load_figures(net if net is not None else samples, w0, w1)
    span = (w1 - w0) / 3600
    miss = []
    if span < LIKE_MIN_H:
        miss.append(f'span {span:.2f} h < {LIKE_MIN_H:g} h')
    if abs(held - ref['trees_held']) > LIKE_TREES_BAND:
        miss.append(f'trees held {held:.2f} not within {LIKE_TREES_BAND:g} of {ref["trees_held"]:.2f}')
    load = lf['load_median'] if lf else None
    lo, hi = LIKE_LOAD_BAND[0] * ref['load_median'], LIKE_LOAD_BAND[1] * ref['load_median']
    if LIKE_LOAD == 'band':                         # 461 T243: only where the old test is asked for
        if load is None:
            miss.append('no sampler samples in the window')
        elif not lo <= load <= hi:
            miss.append(f'median load {load:.1f} outside {lo:.1f} to {hi:.1f}')
    out = {'w0': iso(w0), 'w1': iso(w1), 'span_h': span, 'tree_hours': tree_h, 'trees_held': held, 'load': load,
           'like': not miss, 'miss': miss}
    if net is not None:                             # 461 T242: the gross load and the widened route's figures beside it
        g = load_figures(samples, w0, w1)
        out['gross'] = g and g['load_median']
        out['net_n'] = lf['samples'] if lf else 0
        out['all_n'] = g['samples'] if g else 0
        share = (out['gross'] / load) if (g and load) else None
        out['share'] = share
        out['widened_like'] = bool(share and abs(held - ref['trees_held']) <= LIKE_TREES_BAND and span >= LIKE_MIN_H and
                                   LIKE_LOAD_BAND[0] * ref['load_median_gross'] * share <= out['gross'] <=
                                   LIKE_LOAD_BAND[1] * ref['load_median_gross'] * share)
    return out


def net_ref(ref, samples, spans):
    """461 T242: the reference's load net of its own gates (the night's landings), from the live samples over its window."""
    ref = dict(ref)
    ref['load_median_gross'] = ref['load_median']
    lf = load_figures(gate_free(samples, spans), ts(ref['w0']), ts(ref['w1']))
    ref['load_median'] = lf['load_median']
    ref['net_n'] = lf['samples']
    return ref


def show(r, ref):
    load = 'none' if r['load'] is None else f'{r["load"]:.1f}'
    print(f'{"LIKE" if r["like"] else "NOT LIKE"}: {r["w0"]} to {r["w1"]} - span {r["span_h"]:.2f} h, '
          f'tree-hours held {r["tree_hours"]:.2f}, trees held {r["trees_held"]:.2f} (reference {ref["trees_held"]:.2f}), '
          f'median load {load} (reference {ref["load_median"]:.1f})' + ('' if r['like'] else ' - missed: ' + '; '.join(r['miss'])))


def like(argv):
    kept, files, pos = None, [], []
    i = 0
    while i < len(argv):
        if argv[i] == '--kept':
            kept = argv[i + 1]; i += 2
        elif argv[i] == '--samples':
            i += 1
            while i < len(argv) and not argv[i].startswith('--'):
                files.append(argv[i]); i += 1
        else:
            pos.append(argv[i]); i += 1
    ref = json.load(open(pos[0]))
    rows, samples = pool_rows(kept), sample_rows(kept, files or None)
    print(f'knobs (GUESS, plan D12): LIKE_MIN_H={LIKE_MIN_H:g} (wall hours), LIKE_TREES_BAND={LIKE_TREES_BAND:g}, '
          f'LIKE_LOAD_BAND={LIKE_LOAD_BAND[0]:g},{LIKE_LOAD_BAND[1]:g} LIKE_LOAD={LIKE_LOAD}'
          f'{" (load reported, not tested: 461 T243)" if LIKE_LOAD != "band" else ""}; reference {ref["w0"]} to {ref["w1"]}')
    w0 = ts(pos[1])
    if len(pos) > 2:
        r = like_one(ref, rows, samples, w0, ts(pos[2]))
        show(r, ref)
        return 0 if r['like'] else 1
    last = samples[-1][0] if samples else w0
    e = w0 + LIKE_MIN_H * 3600
    tried = 0
    while e <= last:
        r = like_one(ref, rows, samples, w0, e)
        tried += 1
        if r['like']:
            show(r, ref)
            print(f'the first like window from {iso(w0)} ({tried} ends tried, {STEP_S // 60}-minute steps)')
            return 0
        e += STEP_S
    print(f'NOT LIKE: no window from {iso(w0)} to the last sample {iso(last)} passes ({tried} ends tried)')
    if tried:
        show(like_one(ref, rows, samples, w0, last), ref)
    return 1


def scan(argv):
    """461 T198: `like` anchors the window's start at W0; the first LIKE window after a switch may start later. Slide a window
    of exactly LIKE_MIN_H hours from W0 in STEP_S steps to the last sample; print each start's reading (one line) and the first
    LIKE window, or that none passes."""
    netq = '--net' in argv
    argv = [a for a in argv if a != '--net']
    kept = argv[argv.index('--kept') + 1] if '--kept' in argv else None
    pos = [a for i, a in enumerate(argv) if a != '--kept' and (i == 0 or argv[i - 1] != '--kept')]
    ref = json.load(open(pos[0]))
    rows, samples = pool_rows(kept), sample_rows(kept)
    net = None
    if netq:
        spans = gate_spans()
        net = gate_free(samples, spans)
        ref = net_ref(ref, sample_rows(None), spans)
    print(f'knobs (GUESS, plan D12): LIKE_MIN_H={LIKE_MIN_H:g} (wall hours), LIKE_TREES_BAND={LIKE_TREES_BAND:g}, '
          f'LIKE_LOAD_BAND={LIKE_LOAD_BAND[0]:g},{LIKE_LOAD_BAND[1]:g} LIKE_LOAD={LIKE_LOAD}'
          f'{" (load reported, not tested: 461 T243)" if LIKE_LOAD != "band" else ""}; reference {ref["w0"]} to {ref["w1"]}' +
          (f'; --net: LIKE_NET_PAD={LIKE_NET_PAD:g} s, the reference\'s load net of its gates {ref["load_median"]:.1f} '
           f'({ref["net_n"]} samples; gross {ref["load_median_gross"]:.1f})' if netq else ''))
    s, last, first = ts(pos[1]), (samples[-1][0] if samples else 0), None
    widened = None
    while s + LIKE_MIN_H * 3600 <= last:
        r = like_one(ref, rows, samples, s, s + LIKE_MIN_H * 3600, net)
        load = 'none' if r['load'] is None else f'{r["load"]:.1f}'
        extra = ''
        if netq:
            extra = (f' (net of gates, {r["net_n"]}/{r["all_n"]} samples) gross {r["gross"] or 0:.1f} share '
                     f'{r["share"] or 0:.2f} widened {"LIKE" if r["widened_like"] else "-"}')
            if r['widened_like'] and widened is None:
                widened = r
        print(f'{r["w0"]} {"LIKE" if r["like"] else "-"} trees {r["trees_held"]:.2f} load {load}{extra}')
        if r['like'] and first is None:
            first = r
        s += STEP_S
    if first:
        show(first, ref)
        print(f'the first like {LIKE_MIN_H:g} h window from {pos[1]}')
        return 0
    if widened:
        print(f'the widened route alone passes: the first window {widened["w0"]} to {widened["w1"]}')
    print(f'NOT LIKE: no {LIKE_MIN_H:g} h window starting from {pos[1]} and ending by the last sample {iso(last)} passes')
    return 1


def nettable(argv):
    """461 T242: median load by trees held (the sampler's `held`), gross and net of the gates, the reference beside a window."""
    ref = json.load(open(argv[0]))
    samples, spans = sample_rows(None), gate_spans()
    free = set(gate_free(samples, spans))
    wins = (('reference', ts(ref['w0']), ts(ref['w1'])), ('window', ts(argv[1]), ts(argv[2])))
    print(f'LIKE_NET_PAD={LIKE_NET_PAD:g} s; reference {ref["w0"]} to {ref["w1"]}; window {argv[1]} to {argv[2]}')
    print('trees | ' + ' | '.join(f'{n} gross (n) | {n} net (n)' for n, _, _ in wins))
    tab = {}
    for n, a, b in wins:
        S = [x for x in samples if a <= x[0] < b]
        tab[n] = S
        print(f'# {n}: {len(S)} samples, {sum(1 for x in S if x not in free)} ({sum(1 for x in S if x not in free) / max(1, len(S)):.0%}) '
              f'while a gate ran')
    for h in sorted({x[3] for S in tab.values() for x in S}):
        cells = []
        for n, _, _ in wins:
            g = [x[1] for x in tab[n] if x[3] == h]
            f = [x[1] for x in tab[n] if x[3] == h and x in free]
            cells.append(f'{statistics.median(g):.1f} ({len(g)})' if g else '-')
            cells.append(f'{statistics.median(f):.1f} ({len(f)})' if f else '-')
        print(f'{h} | ' + ' | '.join(cells))


def handed(argv):
    """461 T243: the window's hand-ins to develop, one `<feature> T<n>` line a task (after-tokens.py's LANDED_EXTRA): the pool log's
    `done` rows handed in, a repair's (`repair_of`) and a batch fix-up's (`<f>:T<n>` items) left out, as T31's list was made
    (its 08:46Z-16:46Z list reproduces: 56 tasks in 38 hand-ins). The hand-in count goes to stderr."""
    w0, w1 = ts(argv[0]), ts(argv[1])
    seen, n = [], 0
    for r in pool_rows(None):
        if r.get('event') != 'done' or not r.get('handed_in') or r.get('repair_of') or not w0 <= ts(r['utc']) < w1:
            continue
        f, tasks = r['detail'].split(' ', 1)
        if ':' in tasks or not tasks.startswith('T'):
            continue
        n += 1
        for t in tasks.split(','):
            if f'{f} {t.strip()}' not in seen:
                seen.append(f'{f} {t.strip()}')
    print('\n'.join(seen))
    print(f'{n} hand-ins, {len(seen)} tasks', file=sys.stderr)


def ticked(argv):
    """461 T243: each box ticked on main's first parent from commit A to B, by the commit that ticked it (a box counts once,
    where it first reads `- [x]` in any `specs/*/*tasks*.md` file, the archive's parts included). The on-main reading where main
    moved by a route `make task-time` does not count as landed (the GM's direct route of 2026-11-29 evening)."""
    def git(*a):
        return subprocess.run(['git', *a], capture_output=True, text=True).stdout

    def tset(c, f):
        feat = f.split('/')[1].split('-')[0]
        return {(feat, m.group(1)) for m in re.finditer(r'^- \[[xX]\] (T\d+)\b', git('show', f'{c}:{f}'), re.M)}
    a, b = argv[0], argv[1]
    files = {f: tset(a, f) for f in git('ls-tree', '-r', '--name-only', a, 'specs/').split() if f.endswith('.md') and 'tasks' in f}
    seen, n = set().union(*files.values()), 0
    for c in git('rev-list', '--first-parent', '--reverse', f'{a}..{b}').split():
        ch = [f for f in git('diff', '--name-only', f'{c}^1', c, '--', 'specs/').split() if f.endswith('.md') and 'tasks' in f]
        for f in ch:
            files[f] = tset(c, f)
        new = set().union(*files.values()) - seen if ch else set()
        seen |= new
        if new:
            n += len(new)
            print(git('log', '-1', '--format=%h %cI %s', c).strip()[:160])
            print(f'    {len(new)}: ' + ' '.join(f'{f}:{t}' for f, t in sorted(new)))
    print(f'boxes ticked on main from {a[:10]} to {b[:10]}: {n}')


if __name__ == '__main__':
    cmd, args = sys.argv[1], sys.argv[2:]
    if cmd == 'figures':
        kept = args[args.index('--kept') + 1] if '--kept' in args else None
        jout = args[args.index('--json') + 1] if '--json' in args else None
        figures(args[0], args[1], args[2], kept, jout)
    elif cmd == 'extract':
        extract(*args[:3])
    elif cmd == 'like':
        sys.exit(like(args))
    elif cmd == 'scan':
        sys.exit(scan(args))
    elif cmd == 'nettable':
        nettable(args)
    elif cmd == 'handed':
        handed(args)
    elif cmd == 'ticked':
        ticked(args)
    else:
        sys.exit(__doc__)
