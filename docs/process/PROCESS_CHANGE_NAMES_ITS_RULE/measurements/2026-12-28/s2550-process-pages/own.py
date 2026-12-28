# S2550: of the process pages a builder opened, those of the decisions its task's rule names, the others', and the pages of no decision.
# runs.jsonl: TASK_USAGE_LOGGED's s2536-tokens/split.py <SINCE> <UNTIL> <runs.jsonl>
# usage: own.py <runs.jsonl> <SINCE> <UNTIL> <tree>   (an even share of a call's price to each path it names; characters / 3.3, a GUESS)
import sys, json, re, glob, collections as C
a, b, tree = sys.argv[2:5]
R = [r for r in map(json.loads, open(sys.argv[1])) if a <= r['t0'] < b and r['who'] == 'builder' and r['task']]
P, N = C.Counter(), C.Counter(); any_own = 0; runs = C.Counter(); had = 0
for r in R:
    ids = r['task'][1]; f = glob.glob(f"{tree}/specs/*/standalone-tasks/{ids}.md") + glob.glob(f"{tree}/specs/*/features/{r['task'][0]}-*/tasks/F{r['task'][0]}.{ids}.md")
    rule = re.search(r'(?m)^rule: (.*)', open(f[0]).read()) if f else None
    own = set(re.findall(r'([A-Z][A-Z0-9_]{5,})\.[a-z]', rule[1])) if rule else set()
    had += bool(own); n = r['n']; saw = set()
    for i, (t, ctx, o, price, tools) in enumerate(r['seq']):
        for cl, nm, s, size, err in tools:
            if cl != 'process pages' or err: continue
            var = dict(re.findall(r'\b(\w+)=(docs/process/[\w/]+)', s))
            for k, v in var.items(): s = re.sub(r'\$\{?' + k + r'\}?(?=/)', v, s)
            ps = [p for p in re.findall(r'docs/process/[\w./*{},-]*', s)] or (['docs/process/rule-history'] if 'rule-history' in s else ['docs/process/?'])  # ?: a command cut at 300 letters
            for p in ps:
                m = re.match(r'docs/process/([A-Z][A-Z0-9_]{5,})(.*)', p)
                kind = 'history' if 'history' in p else 'ident.json' if 'ident.json' in p else 'measurements' if 'measurements' in p else 'card' if 'CLAUDE' in p else 'rest'
                w = 'no decision: ' + p.split('/')[2] if not m else ('OWN ' if m[1] in own else 'another ') + kind
                P[w] += size / 3.3 * (2 + .05 * (n - i - 1)) / len(ps); N[w] += 1 / len(ps); saw.add(w)
    for w in saw: runs[w] += 1
    any_own += bool(own) and bool(saw & {'OWN card', 'OWN history', 'OWN ident.json', 'no decision: rule-history'})
print(len(R), 'runs,', had, 'with a rule named,', any_own, 'of them opened its card, history or ident.json, or ran make rule-history')
for w, v in P.most_common(26): print(f'{v/1e6:6.2f} M {N[w]:6.0f} calls in {runs[w]:4d} runs  {w}')
