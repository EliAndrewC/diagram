import json, re, sys, collections
B = json.load(open(sys.argv[1]))
EDITS = re.compile(r'(?im)^[ \t]*(?:job|part|step)[ \t]*\d+\b[^\n]*\b(?:fix|fixes|implement|patch|build it|red-first)\b[^\n]*')
# candidate numbered forms: (1) / 1. / 1) at line start, or inline "(2) ..."
NUM_LINE = re.compile(r'(?im)^[ \t]*(?:\(\d+\)|\d+[.)])[ \t][^\n]*\b(?:fix|fixes|implement|patch|build it|red-first)\b[^\n]*')
NUM_INLINE = re.compile(r'(?i)\(\d+\)[^(\n]*?\b(?:fix|fixes|implement|patch|build it|red-first)\b[^(\n]*')
c = collections.Counter((b['kind'], b['jobs']) for b in B)
print('dispatches by kind, jobs:', sorted(c.items()))
print('inline briefs:', sum(b['inline'] for b in B), 'pointer briefs:', sum(not b['inline'] for b in B))
# guard sees only the prompt
for name, sel in [('measurement', lambda b: b['kind']=='measurement'), ('other', lambda b: b['kind']!='measurement')]:
    S = [b for b in B if sel(b)]
    for rname, rx in [('EDITS', EDITS), ('NUM_LINE', NUM_LINE), ('NUM_INLINE', NUM_INLINE)]:
        hp = [b for b in S if rx.search(b['prompt'])]
        hf = [b for b in S if rx.search(b['full'])]
        print(f'{name} n={len(S)} {rname}: on prompt {len(hp)}, on full brief {len(hf)}')
print('\n--- measurement dispatches')
for b in sorted((b for b in B if b['kind']=='measurement'), key=lambda b: b['ts']):
    e = [m.group(0).strip()[:110] for rx in (EDITS, NUM_LINE, NUM_INLINE) for m in rx.finditer(b['full'])]
    print(b['ts'][:16], b['feature'], b['task'], 'JOBS', b['jobs'], 'inline' if b['inline'] else 'ptr', len(b['full']), '|', e[:3])
