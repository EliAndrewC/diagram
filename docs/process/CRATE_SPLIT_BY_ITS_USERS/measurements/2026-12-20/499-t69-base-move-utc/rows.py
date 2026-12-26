# one line per build (rows.tsv), the columns of T50's rows.tsv, from day.json after served.py
import json
B = json.load(open('/tmp/499-t69-work/day.json'))
k = lambda x: '' if x is None else '%.1f' % (x / 1000)
print('\t'.join('t0 tree make feature task code wall_s slot_wait_s wide class base_rebuild_klines edit_rebuild_klines all_rebuild_klines expected_j4_s other_compiles load1 rustc_machine'.split()))
for d in B:
    f, _, n = (d.get('task') or '').rpartition(':')
    print('\t'.join(str(x) for x in [d['t0'], d['tree'], d.get('make') or '', f or d['feat'], n, d.get('code'), '%.1f' % d['wall'],
          '' if d['wait'] is None else '%.1f' % d['wait'], d.get('wide') or '', d['cls'], k(d['rebuild_lines']), k(d['edit_rebuild_lines']),
          k(d['all_rebuild_lines']), '' if d['expect'] is None else '%.1f' % d['expect'], '%.2f' % d['others'], d['load'], d['rustc_all']]))
