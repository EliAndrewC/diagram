"""461 T31 (plan D12's landing figures, US2, and D13's waits): the lane log over a window, beside the event log's `make land` rows.

Usage (from a tree of the clone): python3 -I after-lane.py W0 W1 FIGURES.py

  W0, W1      UTC ISO bounds, half-open
  FIGURES.py  after-figures.py beside this script: its land_rows/landings read the event log's `make land` rows as D12's script does

Sources, under the common git directory: l7r-lane/lane.jsonl (the runner's rows: `batch`, `run`, `fixup`, `fixed`, `landed`, `eject`,
`revert`, `hold`/`release`, the correctness tier's `snapshot`/`run`/`moved` rows with `tier: check`), builder-pool.log (`done` rows:
the hand-ins and their base) and l7r-events/*.jsonl (D12's `make land` rows, for the reconciliation).

A develop-to-main batch run is classed by its row: code 0 green; else a red naming `first-pass` is REFUSED BEFORE A GATE (the landing's
first pass, before any gate ran, as the night's class), a red naming `review f<n>` and nothing else is a REVIEW RED, and any other red is a
GATE RED (coverage, lint, a test), whether or not review findings rode with it.
"""
import collections as C
import importlib.util
import json
import statistics
import subprocess
import sys


def main():
    w0s, w1s, figs = sys.argv[1], sys.argv[2], sys.argv[3]
    spec = importlib.util.spec_from_file_location('af', figs)
    af = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(af)
    w0, w1 = af.ts(w0s), af.ts(w1s)
    common = subprocess.run(['git', 'rev-parse', '--path-format=absolute', '--git-common-dir'], capture_output=True, text=True,
                            check=True).stdout.strip()
    rows = [json.loads(x) for x in open(f'{common}/l7r-lane/lane.jsonl') if x.strip()]
    rows = [r for r in rows if w0 <= af.ts(r['utc']) < w1]
    print(f'# 461 T31: the lane log, {w0s} to {w1s}')
    print()
    # ---- the develop-to-main batches
    batches = C.OrderedDict()
    for r in rows:
        b = r.get('batch')
        if not b or not b.startswith('lane-'):
            continue
        d = batches.setdefault(b, {'runs': [], 'fixups': 0, 'landed': None, 'formed': None, 'changes': None})
        if r['event'] == 'batch':
            d['formed'] = r['utc']; d['changes'] = len(r.get('changes') or [])
        elif r['event'] == 'run':
            red = r.get('red') or []
            if r.get('code') == 0:
                cls = 'green'
            elif any('first-pass' in x for x in red):
                cls = 'refused before a gate'
            elif red and all(x.startswith('review f') for x in red):
                cls = 'review red'
            else:
                cls = 'gate red'
            d['runs'].append((r['utc'], cls, r.get('minutes', 0.0), len(r.get('set') or [])))
        elif r['event'] == 'fixup':
            d['fixups'] += 1
        elif r['event'] == 'landed':
            d['landed'] = r
    print('## The develop-to-main batches (lane-13 onward)')
    print()
    print('| batch | formed | changes | runs (class, minutes) | fix-ups | ended | changes landed | run minutes |')
    print('|---|---|---|---|---|---|---|---|')
    tot = C.Counter(); mins = 0.0; landed_changes = 0
    for b, d in batches.items():
        L = d['landed']
        ended = 'open at the window\'s end'
        if L:
            ended = L['utc'][11:16] + (f" by {L['ended']['by']}" if L.get('ended') else '')
            landed_changes += len(L.get('landed') or [])
        for _, cls, m, _ in d['runs']:
            tot[cls] += 1; mins += m
        print(f"| {b} | {(d['formed'] or '-')[11:16]} | {d['changes'] if d['changes'] is not None else '-'} | "
              + '; '.join(f'{c} {m:.1f}' for _, c, m, _ in d['runs']) + f" | {d['fixups']} | {ended} | "
              f"{len(L.get('landed') or []) if L else '-'} | {sum(m for _, _, m, _ in d['runs']):.1f} |")
    print()
    n = sum(tot.values())
    print(f'batch runs: {n} - ' + ', '.join(f'{k} {v}' for k, v in sorted(tot.items())) + f'; {mins:.1f} run minutes; '
          f'{landed_changes} changes landed on main in {sum(1 for d in batches.values() if d["landed"] and d["landed"].get("landed"))} '
          f'batches')
    print()
    # ---- the correctness tier (staging to develop)
    chk = [r for r in rows if r.get('tier') == 'check' and r['event'] == 'run']
    red = [r for r in chk if r.get('code')]
    m = [r.get('minutes', 0.0) for r in chk]
    print('## The correctness tier (staging to develop)')
    print()
    if chk:
        print(f'runs: {len(chk)}, red {len(red)} ({", ".join(r["id"] + " " + "/".join(r.get("red") or []) for r in red)}); minutes '
              f'median {statistics.median(m):.1f}, total {sum(m):.1f}')
    ej = [r for r in rows if r['event'] == 'eject']
    print(f'ejections (a change reverted off staging, a repair filed): {len(ej)} - '
          + ', '.join(f"{r['utc'][11:16]} {r['batch']} {r['change'][:10]} -> {r.get('repair')}" for r in ej))
    print()
    # ---- holds
    print('## Holds (the lane held by hand)')
    print()
    open_ = None
    for r in rows:
        if r['event'] == 'hold':
            open_ = r
        elif r['event'] == 'release' and r.get('held_since'):
            a = max(af.ts(r['held_since']), w0)
            print(f"- {af.iso(a)[11:16]} to {r['utc'][11:16]} ({(af.ts(r['utc']) - a) / 60:.1f} min): {r['reason'][:160]}")
    print()
    # ---- the hand-ins (pool log)
    done = [json.loads(x) for x in open(f'{common}/builder-pool.log') if x.strip()]
    done = [r for r in done if r['event'] == 'done' and w0 <= af.ts(r['utc']) < w1]
    k = C.Counter((('hand-in' if r.get('handed_in') else 'no hand-in'), ('repair ' if r.get('repair_of') else '')
                   + ('fix-up of a batch' if ':' in r['detail'] else 'task')) for r in done)
    print('## The pool\'s done rows')
    print()
    for (a, b), v in sorted(k.items()):
        print(f'- {a}, {b}: {v}')
    print()
    # ---- the event log's make land rows, beside the lane's runs (T02: reconcile over one batch before comparing)
    ev = af.land_rows(None, w0, w1)
    ends = sorted((r for r in ev if r['step'] == 'end'), key=lambda r: r['t'])
    print('## Reconciliation: the event log\'s `make land` attempts (D12\'s source at the night) beside the lane\'s batch runs')
    print()
    print('attempts by D12\'s rule:', dict(af.landings(ev)))
    runs = [(t, b, c) for b, d in batches.items() for t, c, _, _ in d['runs']]
    for e in ends:
        a, z = af.ts(e['t0']), af.ts(e['t1'])
        near = [f'{b} {c} at {t[11:19]}' for t, b, c in runs if a - 5 <= af.ts(t) <= z + 5]
        print(f"- {e['t0'][11:19]} to {e['t1'][11:19]} clone {str(e.get('clone')).split('/')[-1]} landed={bool(e.get('landed'))}: "
              f"{'; '.join(near) or 'no lane run ends in its span'}")


if __name__ == '__main__':
    main()
