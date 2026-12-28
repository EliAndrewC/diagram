# what the first-round reviews of a process rule read of the histories, before they open open-last.md and after; what their searches printed; and
# with `replay`, the words of those searches asked again by `make rule-history WORDS=`, all of a run in one call.
# usage, from the tree's root: reads.py <the lines of s2568-after/runs.py> [replay]
import json, os, re, subprocess, sys, statistics as st
HIST = re.compile(r'histor(y\.md|y/|ies/)')
def text(c): return c if isinstance(c, str) else '\n'.join(z.get('text', '') for z in c or [] if isinstance(z, dict))
def reads(name, c):
    # a history page printed by cat, sed, head, tail or git show, or the Read tool; not a grep, not the bundle's commit.md, not a listing
    c = re.sub(r'\S*histories/commit\.md|ls [^;&|]*histories\S*', '', c)
    if name == 'Read': return bool(HIST.search(c))
    if 'open-last' in c or 'rule-history' in c: return False
    parts = [p for p in re.split(r'[;\n]|&&', c) if not re.search(r'\bgit\b.*\bgrep\b|^\s*grep|\| *grep', p)]
    return any(re.search(r'\b(cat|sed -n|head|show|tail)\b', p) and HIST.search(p) for p in parts)
def calls(f):
    out, res = [], {}
    for l in open(f, errors='replace'):
        try: c = (json.loads(l).get('message') or {}).get('content')
        except ValueError: continue
        for x in c if isinstance(c, list) else []:
            if x.get('type') == 'tool_use': out.append((x['id'], x['name'], x['input'].get('command') or x['input'].get('file_path') or ''))
            elif x.get('type') == 'tool_result': res[x['tool_use_id']] = text(x.get('content'))
    return [(n, c, res.get(i, '')) for i, n, c in out]
line = lambda s: re.sub(r'^\s*\d+\t', '', s).strip()
rows, again, named, by_head, by_grep = {}, [], 0, 0, 0
for l in open(sys.argv[1]):
    r = json.loads(l); m = r['man'] or ''
    if 'THE PROCESS RULE COMES FIRST' not in m or 'each stands there whole' not in m: continue
    all_ = calls(r['f']); last = [k for k, (n, c, o) in enumerate(all_) if 'open-last' in c and 'cat >' not in c]
    first = last[0] if last else len(all_)
    held = {line(s) for k in last for s in all_[k][2].splitlines()}
    b = [o for n, c, o in all_[:first] if reads(n, c)]; a = [o for n, c, o in all_[first + 1:] if reads(n, c)]
    g = [(c, o) for n, c, o in all_ if 'grep' in c and 'docs/process' in c and not reads(n, c)]
    lines = [line(s) for o in b for s in o.splitlines() if len(line(s)) > 50]
    rows.setdefault((r['who'], 'sonnet' if 'sonnet' in r['model'] else 'opus'), []).append(
        (len(b), len(a), len(lines), sum(s in held for s in lines), sum(len(o) for c, o in g), any('rule-history' in c and 'WORDS=' in c for n, c, o in all_)))
    if sys.argv[2:] != ['replay'] or r['who'] != 'rule-check' or 'sonnet' not in r['model']: continue
    words, old = [], ''
    for n, c, o in all_[:first]:
        if 'grep' in c and 'docs/process' in c:
            w = [x or y for x, y in re.findall(r"""(?:-e|-E)\s+(?:'([^']+)'|"([^"$]+)")""", c)]
            words += w; old += o if w else ''
    if not words: continue
    new = subprocess.run(['make', '-s', 'rule-history', 'WORDS=' + '|'.join(dict.fromkeys(words)), 'HISTORIES=' + re.search(r'HISTORIES=(\S+/histories)', m)[1]],
        capture_output=True, text=True, errors='replace', env=dict(os.environ, L7R_GATE_OWN_BUILD='1')).stdout
    said = re.search(r'"attempts"\s*:\s*\[(.*?)\]', ' '.join(c for n, c, o in all_ if 'process_rule' in c), re.S)
    ids = set(re.findall(r'\b(?:S\d{3,4}|\d{3} T\d+)\b', said[1])) if said else set()
    heads = ' '.join(x for x in new.splitlines() if x.startswith('- '))
    again.append((len(old), len(new))); named += len(ids); by_head += sum(i in heads for i in ids); by_grep += sum(i in old for i in ids)
for k, x in sorted(rows.items()):
    print(*k, 'runs', len(x), '| read a history before open-last.md', sum(q[0] > 0 for q in x), '| only after', sum(q[0] == 0 and q[1] > 0 for q in x),
        '| lines read before', sum(q[2] for q in x), 'of them in open-last.md', sum(q[3] for q in x), '| greps printed, middle KB', st.median(q[4] for q in x) / 1000, '| used WORDS=', sum(q[5] for q in x))
if again:
    print('replayed', len(again), '| greps, middle KB', st.median(q[0] for q in again) / 1000, '| the search', st.median(q[1] for q in again) / 1000,
        '| attempts named', named, '| under a heading of the search', by_head, '| anywhere in what grep printed', by_grep)
