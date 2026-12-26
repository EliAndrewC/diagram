# the correctness tier's Phase lines since 2026-12-14, each once, into /tmp/standalone-s1934-tier.jsonl, which the other scripts here read
import json,glob
seen=set()
out=open('/tmp/standalone-s1934-tier.jsonl','w')
for f in glob.glob('/diagram/.git/l7r-events*/**/*.jsonl',recursive=True):
    for l in open(f,errors='replace'):
        if '"make":"check-tier"' not in l or '"Phase"' not in l or l in seen: continue
        seen.add(l)
        try:d=json.loads(l)
        except ValueError: continue
        if d.get('ev')=='Phase' and d.get('t0','')>='2026-12-14' and 't1' in d: out.write(l)
