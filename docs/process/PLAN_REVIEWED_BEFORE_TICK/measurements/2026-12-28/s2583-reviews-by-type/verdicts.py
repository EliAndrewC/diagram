# S2583: adds to each spec-fidelity run its whole last words and its verdict (what it recorded, else how its reply opens). usage: verdicts.py <runs.jsonl> <out.jsonl>
import sys, json, re
n = none = 0
with open(sys.argv[2], 'w') as h:
    for l in open(sys.argv[1]):
        r = json.loads(l)
        if r['who'].startswith('spec-fidelity'):
            last, rec, files = '', [], []
            for x in open(r['f'], errors='replace'):
                if '"assistant"' not in x: continue
                d = json.loads(x)
                if d.get('type') != 'assistant': continue
                for c in (d.get('message') or {}).get('content') or []:
                    if c.get('type') == 'text': last = c['text']
                    elif c.get('type') == 'tool_use':
                        s = json.dumps(c['input'])
                        if 'plan-verdict' in s: rec += re.findall(r'(?:VERDICT=\W*|verdict\W{2,12})(BLOCKED|CLEAR)', s)
                        elif '"verdict' in s or 'verdict\\"' in s: rec += re.findall(r'verdict\W{2,12}(BLOCKED|CLEAR)', s)
            v = re.findall(r'\b(BLOCKED|CLEAR|NOT LEGITIMATE)\b', last)
            r['words'] = last; r['verdict'] = rec[-1] if rec else ('CLEAR' if v[0] == 'CLEAR' else 'BLOCKED') if v else None
            n += 1; none += r['verdict'] is None
        h.write(json.dumps(r) + '\n')
print(n, 'reviews,', none, 'with no verdict read')
