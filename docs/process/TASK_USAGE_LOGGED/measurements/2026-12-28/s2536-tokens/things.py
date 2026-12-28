# S2536: the price of each thing read, command by command: its result's tokens (characters / 3.3, a GUESS) written once and read again in
# every later call of the run. usage: things.py <runs.jsonl> <SINCE> <UNTIL> <who>
import sys, json, re, collections as C
a, b, who = sys.argv[2:5]
R = [r for r in map(json.loads, open(sys.argv[1])) if a <= r['t0'] < b and r['who'] == who]
T = sum(r['price'] for r in R)
def names(name, s):
    if name != 'Bash': return [name + ' ' + re.sub(r'.*/(\.worktrees/[^/]+/)', '', s)[:80]] if name == 'Read' else [name]
    m = re.findall(r'make (?:-\S+ )*([a-z][a-z-]+)', s)
    if m: return ['make ' + m[0]]
    p = re.findall(r'(?:[\w.-]+/)+[\w.-]+\.(?:md|rs|json|mk|sh)', s)
    if p: return ['sh ' + re.sub(r'^.*\.worktrees/[^/]+/', '', x) for x in p[:6]]
    if re.search(r'git (-C \S+ )?(grep|log|show|diff|status)', s): return ['git ' + re.search(r'git (?:-C \S+ )?(grep|log|show|diff|status)', s)[1]]
    return ['sh ' + ' '.join(s.split()[:2])[:40]]
P, N, E = C.Counter(), C.Counter(), C.Counter()
for r in R:
    n = r['n']; w = 2 if who == 'builder' else 1.25
    for i, (t, ctx, o, price, tools) in enumerate(r['seq']):
        for cl, nm, s, size, err in tools:
            x = names(nm, s); v = size / 3.3 * (w + .05 * (n - i - 1)) / len(x)
            for y in x:
                y = re.sub(r'S\d{2,4}|T\d+', '#', y); P[y] += v; N[y] += 1
            if err: E[names(nm, s)[0]] += 1
print(f"{who} {a}: {len(R)} runs, {T/1e6:.1f} M; share of its price, k a run, times a run")
for y, v in P.most_common(45): print(f"{v/T:6.2%} {v/len(R)/1e3:7.1f} {N[y]/len(R):5.2f}  {y}")
print('failed or refused:', E.most_common(14))
