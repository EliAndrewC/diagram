"""461 T31: trees held and median load over pieces of the after window (no D12 figure: a reading beside it)."""
import sys, importlib.util
spec = importlib.util.spec_from_file_location('af', sys.argv[1]); af = importlib.util.module_from_spec(spec); spec.loader.exec_module(af)
rows = af.pool_rows(None); S = af.sample_rows(None)
P = [('the whole window', [('2026-11-29T08:46:00Z', '2026-11-29T16:46:00Z')]),
     ('before the no-builder gap', [('2026-11-29T08:46:00Z', '2026-11-29T12:08:00Z')]),
     ('the no-builder gap (12:08Z-14:10Z, the GM away on 461 T157)', [('2026-11-29T12:08:00Z', '2026-11-29T14:10:00Z')]),
     ('after the gap', [('2026-11-29T14:10:00Z', '2026-11-29T16:46:00Z')]),
     ('the window less the gap (two pieces)', [('2026-11-29T08:46:00Z', '2026-11-29T12:08:00Z'), ('2026-11-29T14:10:00Z', '2026-11-29T16:46:00Z')]),
     ('from 16:00Z (the brief: two builders after a memguard kill)', [('2026-11-29T16:00:00Z', '2026-11-29T16:46:00Z')])]
for name, pieces in P:
    th = h = 0.0; loads = []; held = []
    for a, b in pieces:
        w0, w1 = af.ts(a), af.ts(b)
        t, _, _ = af.concurrency(rows, w0, w1); th += t; h += (w1 - w0) / 3600
        for s in S:
            if w0 <= s[0] < w1:
                loads.append(s[1]); held.append(s[3])
    import statistics as st
    print(f'{name}: {h:.2f} h wall, {th:.2f} tree-hours, trees held {th / h:.2f} (sampler mean {st.mean(held):.2f}), '
          f'median load {st.median(loads):.1f} ({len(loads)} samples)')
