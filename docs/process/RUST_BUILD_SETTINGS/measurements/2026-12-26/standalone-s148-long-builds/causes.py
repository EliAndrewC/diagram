# own-crate unit minutes by why it was compiled and by optimization, all pool builds and the long ones
import json,collections,re
rows=json.load(open('/tmp/standalone-s148-2026-12-25.json'))
c=collections.Counter()
for d in rows:
    if d.get('step')!='build' or not re.search(r'/b\d+$',d.get('clone') or ''): continue
    for x in d.get('units')or[]:
        w=x.get('why') or 'none'; g='nothing kept' if w.startswith('none') else 'a crate below moved' if w.startswith(('dep','Unit')) else 'own edit' if w.startswith(('file','gone')) else 'other'
        c[(g,x.get('profile'))]+=x.get('secs',0)/60
for k,v in c.most_common(9): print(k,round(v))
# which file roots set off the dep rebuilds
r=collections.Counter()
for d in rows:
    if d.get('step')!='build' or not re.search(r'/b\d+$',d.get('clone') or ''): continue
    own=[x for x in d.get('units')or[] if x['crate'].startswith('l7r')]
    f={x['crate'] for x in own if (x.get('why')or'').startswith(('file','gone'))}
    low=[z for z in('l7r_text','l7r_os','l7r_held_git','l7r_base','l7r_records','l7r_paths','l7r_tree_walk','l7r_event_log','l7r_queue','l7r_lane_facts','l7r_lane','l7r_gate_core') if z in f]
    r[low[0] if low else (sorted(f)[0] if f else 'none')]+=sum(x.get('secs',0) for x in own if (x.get('why')or'').startswith('dep'))/60
print(r.most_common(12))
