# S2536: the first words of the builders' refused or failed calls, and what blocks a review of a process rule alone. usage: reds.py <runs.jsonl> <SINCE> <UNTIL>
import sys, json, re, collections as C, statistics as st
F, a, b = sys.argv[1:4]
A = [json.loads(l) for l in open(F)]; T = sum(r['price'] for r in A if a <= r['t0'] < b)
c, v, ex = C.Counter(), C.Counter(), {}
for r in A:
    if r['who'] != 'builder' or not a <= r['t0'] < b: continue
    pr, fail, mm = {}, [], set()
    for s in r['seq']: pr.setdefault(s[0], s[3])
    for l in open(r['f'], errors='replace'):
        try: d = json.loads(l)
        except ValueError: continue
        m = d.get('message') or {}
        if d.get('type') == 'assistant' and m.get('id') not in mm:
            mm.add(m.get('id'))
            for f in fail: v[f] += pr.get(d['timestamp'][:19], 0) / len(fail)
            fail = []
        elif d.get('type') == 'user' and isinstance(m.get('content'), list):
            for x in m['content']:
                if x.get('type') == 'tool_result' and x.get('is_error'):
                    y = x.get('content'); y = y if isinstance(y, str) else ' '.join(q.get('text', '') for q in y or [])
                    y = re.sub(r'\s+', ' ', y)
                    k = re.sub(r'^.*?l7r-hook\S*\]?:? *', '', y) if 'l7r-hook' in y[:200] else y
                    k = re.sub(r'/\S+|\d[\d,.]*|\b[SbT]#?\d+', '#', k)[:46]
                    c[k] += 1; fail.append(k); ex.setdefault(k, y[:260])
for k, n in v.most_common(16): print(f"{n/T:.2%} {c[k]}: {k} << {ex[k]}")
S = [r for r in A if r['who'] == 'spec-fidelity' and r['t0'] >= '2026-12-26' and re.search(r"process rule", r['first'] + r['last'], re.I) and not r['tot']['w1']]
K = [r for r in S if 'BLOCKED' in r['last'][:500]]
att = [r for r in K if re.search(r"Attempts[^|\n]{0,60}(\||:|-)[^\n]{0,40}(narrowing|NOT LEG|FAIL)|Attempts\W{1,8}[^\n]{0,60}(which blocks|NOT LEGITIMATE)", r['last'])]
code = [r for r in K if re.search(r'change (to )?(what is built|the code)|code (is wrong|does not)|no test', r['last'], re.I) and not re.search(r'no change to (what|the code)', r['last'], re.I)]
print(f"\nreviews that judge a process rule since 12-26: {len(S)}, blocked {len(K)}, on the earlier attempts {len(att)}, naming code {len(code)}")
h = C.defaultdict(list)
for r in S: h[r['t0'][5:11] + '%02d' % (int(r['t0'][11:13]) // 6 * 6)].append(r)
for k in sorted(h): print(k, len(h[k]), f"{sum(r['price'] for r in h[k])/1e6:.1f} M, middle {st.median(r['price'] for r in h[k])/1e3:.0f} k")
