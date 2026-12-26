import json,collections,statistics as S
rows=json.load(open('/tmp/501-t58-w/rows.json'))
def fold(a):
    c=collections.Counter()
    for k,v in a.items():
        inn=k.split(': ')[-1]
        if k.startswith('no builder') or k=='launch': g=k
        elif inn in('slot wait','tool build','compile','dependents check','test','lint','coverage'): g=inn
        elif k.startswith(('plan tools','review')): g='plan section, review and its tools'
        elif k.startswith('hand-in'): g='hand-in (rest)'
        elif k.startswith('checks'): g='checks (rest)'
        elif k=='model': g='model'
        else: g='reads, edits, waits, other'
        c[g]+=v
    return c
for nm,lo,hi in(('12-01..12-13','2026-12-01','2026-12-14'),('12-14..12-19','2026-12-14','2026-12-20'),('12-20 on','2026-12-20','2027')):
  for ty in('single done','single moot','fixup'):
    rs=[r for r in rows if r['tr'] and lo<=r['utc']<hi and (r['type'].startswith('fixup') if ty=='fixup' else not r['type'].startswith('fixup') and (r['end']=='done')==(ty=='single done'))]
    if not rs: continue
    m=[r['min'] for r in rs];tot=sum(m)
    q=[r['queue'] for r in rs if r['queue'] is not None]
    print(f"\n{nm} {ty}: n={len(rs)} of {sum(1 for r in rows if lo<=r['utc']<hi and (r['type'].startswith('fixup') if ty=='fixup' else not r['type'].startswith('fixup') and (r['end']=='done')==(ty=='single done')))}, median {S.median(m):.1f}, max {max(m):.0f}, total {tot:.0f}; open-to-brief median {S.median(q) if q else 0:.1f} max {max(q or [0]):.0f}")
    F=[fold(r['acc']) for r in rs]; c=sum(F,collections.Counter())
    for k,v in c.most_common(): print(f"   {k:38}{v:6.0f} {100*v/tot:5.1f}%  median {S.median([f[k] for f in F]):5.1f}")
print()
for r in rows:
    if r['utc']>='2026-12-20' and r['tr'] and not r['type'].startswith('fixup'):
        print(r['r'],r['type'],r['end'],round(r['min']),[(k,round(v,1)) for k,v in fold(r['acc']).most_common(7)])
        for x in r['long'][:7]: print('      ',x[0],x[1],x[2][:170])
