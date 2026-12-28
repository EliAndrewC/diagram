# The compiles of l7r_guard_command_rules' own test program in builders' trees, by ten hours UTC (S2263): python3 -I by_hours.py
import json,glob,collections
seen=set();d=collections.defaultdict(list)
for p in glob.glob('/diagram/.git/l7r-events/*.jsonl'):
  for l in open(p,errors='replace'):
    if 'command_rules' in l and '"units"' in l and '"step":"build"' in l and l not in seen:
      seen.add(l)
      e=json.loads(l)
      if '/.worktrees/b' not in (e.get('clone') or ''): continue
      for u in e['units']:
        if u['crate'].replace('-','_')=='l7r_guard_command_rules' and not u.get('served') and u.get('secs') and u['kind'].startswith('test-lib'): d[e['t0'][:12]].append(u['secs'])
for k in sorted(d): v=sorted(d[k]); print(k,len(v),'median',v[len(v)//2],'sum min',round(sum(v)/60,1))
