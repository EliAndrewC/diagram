# every run of the agents that judge a plan or a process rule between <SINCE> and <UNTIL>, priced by S2536's split.py, one line a run, each with the MANIFEST
# as its own transcript shows it: a bundle's folder is written again by a later round, so the file on the disk may be another round's.
# usage, from the tree's root: runs.py <SINCE> <UNTIL> <out>
import json, glob, os, sys
sys.path.insert(0, os.path.abspath(__file__).split('docs/process/')[0] + 'docs/process/TASK_USAGE_LOGGED/measurements/2026-12-28/s2536-tokens')
import split
def manifest(f):
    for l in open(f, errors='replace'):
        try: d = json.loads(l)
        except ValueError: continue
        c = (d.get('message') or {}).get('content')
        if d.get('type') != 'user' or not isinstance(c, list): continue
        for x in c:
            if isinstance(x, dict) and x.get('type') == 'tool_result':
                y = x.get('content'); y = y if isinstance(y, str) else '\n'.join(z.get('text', '') for z in y or [] if isinstance(z, dict))
                if 'Plan review bundle' in y[:400] or 'THE PROCESS RULE' in y: return y
if __name__ == '__main__':
    with open(sys.argv[3], 'w') as h:
        for m in glob.glob(split.P + '/*/**/*.meta.json', recursive=True):
            try: t = str(json.load(open(m)).get('agentType'))
            except (OSError, ValueError): continue
            r = split.run(m[:-10] + '.jsonl') if t in ('plan-review', 'rule-check', 'spec-fidelity') else None
            if r: r['man'] = manifest(r['f']); h.write(json.dumps(r) + '\n')
