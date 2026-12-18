#!/usr/bin/env python3
# 489 T82: one row a MODE 4 pass (plan review, batch review, fix-up check) from the agent transcripts, read-only.
# usage: audit.py <SINCE iso> <UNTIL iso> <out dir>   (from a tree of the repository)
import sys, os, re, json, glob, subprocess, calendar, time
since, until, out = sys.argv[1:4]
P = os.path.expanduser('~/.claude/projects')
def ep(t): return calendar.timegm(time.strptime(t[:19], '%Y-%m-%dT%H:%M:%S'))
def text(c): return c if isinstance(c, str) else '\n'.join(x.get('text', '') for x in c or [] if isinstance(x, dict) and x.get('type') == 'text')
def lines(f):
    with open(f, errors='replace') as h:
        for l in h:
            try: yield json.loads(l)
            except ValueError: pass
def first_prompt(f):
    for i, r in enumerate(lines(f)):
        if r.get('type') == 'user': return text((r.get('message') or {}).get('content')), r.get('timestamp') or ''
        if i > 40: break
    return '', ''
# kind tags: feature+task -> kind, and the lead tags
kinds, tags = {}, {}
g = subprocess.run(['git', 'grep', '-E', r'^- \[[ xX]\] T[0-9]+ ', '--', 'specs/4*'], capture_output=True, text=True).stdout
for l in g.splitlines():
    m = re.match(r'specs/(\d{3})[^:]*:- \[.\] (T\d+) (.*)', l)
    if not m: continue
    k = (m[1], m[2]); km = re.search(r'\[kind: ([a-z]+/[a-z]+)\]', m[3])
    if km: kinds[k] = km[1]
    lead = re.match(r'((?:\[[^\]]*\] ?)+)', m[3])
    for t in ('measurement', 'perf', 'bugfix', 'procedure'):
        if lead and re.search(r'\[' + t, lead[1]): tags.setdefault(k, set()).add(t)
rows, parents, gone = [], {}, 0
cut = ep(since)
SRC = re.compile(r'(^|/)(rust|scripts|l7r|Makefile|make|\.claude)(/|$)')
def parent(f):
    if f in parents: return parents[f]
    brief, ev = None, []
    if os.path.exists(f):
        for r in lines(f):
            msg = r.get('message') or {}
            if r.get('type') == 'user' and brief is None:
                m = re.search(r'BUILDER-BRIEF (\S+) ((?:T|r)\d+(?:,(?:T|r)\d+)*) KIND=(\S+)', text(msg.get('content')))
                brief = [m[1], m[2], m[3]] if m else False
            if r.get('type') == 'assistant' and r.get('timestamp'):
                for c in msg.get('content') or []:
                    if isinstance(c, dict) and c.get('type') == 'tool_use':
                        i = c.get('input') or {}
                        ev.append((ep(r['timestamp']), c.get('name'), i.get('file_path') or i.get('command') or ''))
    parents[f] = (brief or None, ev); return parents[f]
for f in glob.glob(P + '/-diagram*/**/subagents/**/*.jsonl', recursive=True):
    try:
        if os.path.getmtime(f) < cut: continue
    except FileNotFoundError:
        gone += 1; continue
    p, t0 = first_prompt(f)
    if not p.startswith('MODE 4') or not (since <= t0 < until): continue
    typ = 'plan' if 'PLAN REVIEW' in p[:60] else 'fixup-check' if 'fix-up check' in p[:60] else 'batch' if 'batched' in p[:60] else 'other'
    use, last, t1 = {}, '', t0
    for r in lines(f):
        t1 = max(t1, r.get('timestamp') or '')
        if r.get('type') != 'assistant': continue
        m = r['message']; u = m.get('usage') or {}
        v = [u.get(x) or 0 for x in ('input_tokens', 'cache_creation_input_tokens', 'cache_read_input_tokens', 'output_tokens')]
        o = use.get(m.get('id'))
        use[m.get('id')] = v if not o else [max(a, b) for a, b in zip(o, v)]
        if text(m.get('content')).strip(): last = text(m.get('content'))
    tot = [sum(x) for x in zip(*use.values())] or [0] * 4
    # the verdict: the one the text gives as recorded or as "Verdict:", else its first; "the BLOCKED verdict" names an earlier one
    # make plan-verdict's own line, `<VERDICT> recorded for`, comes first
    v = re.search(r'\b(BLOCKED|CLEAR)\W* recorded for', last) or re.search(r'(?:[Vv]erdict(?: is)?:?\W*|recorded (?:it |this )?(?:as )?(?:an? )?\W*|plan-verdict: )(BLOCKED|CLEAR|FINDINGS|CLEAN)\b', last) or re.search(r'(?<!the )(?<!later )\b(BLOCKED|CLEAR|FINDINGS|CLEAN)\b(?! verdict)', last)
    pf = f.split('/subagents/')[0] + '.jsonl'
    brief, ev = parent(pf)
    feat = re.search(r'feature (\d{3})', p)
    rows.append(dict(type=typ, t0=t0[:19], wall=ep(t1) - ep(t0), fresh=tot[0] + tot[1], cached=tot[2], out=tot[3], verdict=v[1] if v else '?',
        brief=brief, feature=feat[1] if feat else None, prompt=p[:400], last=last, file=f, parent=pf, end=ep(t1)))
rows.sort(key=lambda r: r['t0'])
for r in rows:
    b = r['brief']; ts = b[1].split(',') if b else re.findall(r'\b(T\d+)\b', r['prompt'])
    f = b[0] if b else r['feature']; r['tasks'] = [f'{f} {t}' for t in ts]
    ks = [kinds[(f, t)] for t in ts if (f, t) in kinds]; r['kind'] = ks[0] if ks else 'untagged'
    r['tags'] = sorted(set().union(*[tags.get((f, t), set()) for t in ts])) if ts else []
for r in rows:
    if r['type'] != 'plan': continue
    same = [x for x in rows if x['type'] == 'plan' and x['parent'] == r['parent'] and x['tasks'] == r['tasks'] and x['t0'] > r['t0']]
    r['round'] = 1 + sum(1 for x in rows if x['type'] == 'plan' and x['parent'] == r['parent'] and x['tasks'] == r['tasks'] and x['t0'] < r['t0'])
    if r['verdict'] != 'BLOCKED': continue
    stop = ep(same[0]['t0']) if same else r['end'] + 10**7
    def is_src(e): return e[1] in ('Edit', 'Write') and bool(SRC.search(e[2].split('.worktrees/')[-1].partition('/')[2]))
    WR = re.compile(r"sed -i|perl -\S*i|write_text|\.write\(|open\([^)]*['\"]w|cat >|tee ")
    def sh_src(e): return e[1] == 'Bash' and bool(WR.search(e[2])) and bool(re.search(r"\b(rust|scripts)/[\w/.-]+\.(rs|sh|md|toml)|\bMakefile\b", WR.split(e[2])[0] + e[2][WR.search(e[2]).start():][:600]))
    def sh_doc(e): return e[1] == 'Bash' and bool(WR.search(e[2])) and bool(re.search(r"\b(specs|docs)/", e[2]))
    allev = parents[r['parent']][1]
    r['src_before'] = sum(1 for e in allev if e[0] < r['end'] - 5 and (is_src(e) or sh_src(e)))
    ev = [e for e in parents[r['parent']][1] if r['end'] - 5 <= e[0] <= stop]
    r['next'] = same[0]['verdict'] if same else None
    r['rework_s'] = stop - r['end'] if same else None
    r['src_edits'] = sorted({e[2].split('.worktrees/')[-1] for e in ev if e[1] in ('Edit', 'Write') and SRC.search(e[2].split('.worktrees/')[-1].partition('/')[2])})
    r['doc_edits'] = sorted({e[2].split('.worktrees/')[-1] for e in ev if e[1] in ('Edit', 'Write')} - set(r['src_edits']))
    r['shell_src'] = [e[2][:300] for e in ev if sh_src(e)]
    r['shell_doc'] = [e[2][:300] for e in ev if sh_doc(e)]
    r['filed'] = [e[2][:300] for e in ev if e[1] == 'Bash' and 'task-add' in e[2]]
json.dump(rows, open(out + '/489-t82-passes.json', 'w'))
json.dump({'kinds': {' '.join(k): v for k, v in kinds.items()}, 'tags': {' '.join(k): sorted(v) for k, v in tags.items()}}, open(out + '/489-t82-kinds.json', 'w'))
from collections import Counter
print(len(rows), Counter((r['type'], r['verdict']) for r in rows)); print(Counter(r['t0'][:10] for r in rows if r['type'] == 'plan'))
print('plan passes with a builder brief', sum(1 for r in rows if r['type'] == 'plan' and r['brief']), 'kinds', Counter(r['kind'] for r in rows if r['type'] == 'plan'))
print('listed transcripts that no longer exist:', gone)
