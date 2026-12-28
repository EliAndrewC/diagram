# S2536: the tables from split.py's runs. usage: tables.py <runs.jsonl> <SINCE> <UNTIL>
import sys, json, collections as C, statistics as st
R = [json.loads(l) for l in open(sys.argv[1])]
a, b = sys.argv[2:4]
W = [r for r in R if a <= r['t0'] < b]
M = 1e6
T = sum(r['price'] for r in W)
print(f"{a} to {b}: {len(W)} runs, {sum(r['n'] for r in W)} calls, price {T/M:.1f} M\n")
g = C.defaultdict(list)
for r in W: g[r['who']].append(r)
print('| who | runs | calls | price M | share | read | written | written again | output | middle run k | middle calls | tokens M |')
for w, x in sorted(g.items(), key=lambda q: -sum(r['price'] for r in q[1]))[:28]:
    s = lambda k: sum(r[k] for r in x)
    print(f"| {w[:44]} | {len(x)} | {s('n')} | {s('price')/M:.2f} | {s('price')/T:.1%} | {s('reads')/M:.2f} | {s('writes')/M:.2f} | {s('again')/M:.2f} | {s('out')/M:.2f} | {st.median(r['price'] for r in x)/1e3:.0f} | {st.median(r['n'] for r in x):.0f} | {sum(sum(r['tot'].values()) for r in x)/M:.0f} |")
def inside(x, name):
    if not x: return
    t = sum(r['price'] for r in x); n = len(x)
    print(f"\n{name}: {n} runs, {t/M:.1f} M, {t/T:.1%} of all; a run {t/n/1e3:.0f} k, {sum(r['n'] for r in x)/n:.1f} calls; over 150,000 of context {sum(r['big'] for r in x)/t:.0%}")
    p, u = C.defaultdict(lambda: [0, 0, 0]), C.defaultdict(lambda: [0, 0])
    for r in x:
        for k, v in r['parts'].items():
            for i in range(3): p[k][i] += v[i]
        for k, v in r['turns'].items(): u[k][0] += v[0]; u[k][1] += v[1]
    print('| what the context holds | entered k a run | written k | read again k | share of price |')
    for k, v in sorted(p.items(), key=lambda q: -q[1][0] - q[1][1]): print(f"| {k} | {v[2]/n/1e3:.1f} | {v[0]/n/1e3:.1f} | {v[1]/n/1e3:.1f} | {(v[0]+v[1])/t:.1%} |")
    print(f"| output | | {sum(r['out'] for r in x)/n/1e3:.1f} | | {sum(r['out'] for r in x)/t:.1%} |")
    print(f"| written again (cache lost) | | {sum(r['again'] for r in x)/n/1e3:.1f} | | {sum(r['again'] for r in x)/t:.1%} |")
    print('| what the call was for | calls a run | price share |')
    for k, v in sorted(u.items(), key=lambda q: -q[1][1]): print(f"| {k} | {v[0]/n:.1f} | {v[1]/t:.1%} |")
inside([r for r in W if r['who'] == 'builder'], 'builders')
inside([r for r in W if r['who'] == 'spec-fidelity'], 'plan reviews')
