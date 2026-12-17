# 477 T664: each workspace crate's lines of Rust (its own directory, nested crates excluded; test lines are files under a tests/
# directory or named tests.rs / *_tests.rs) and its workspace dependents (transitive, normal dependencies only), from
# `cargo metadata --format-version 1 --no-deps` saved as <W>/meta.json; writes <W>/crates.tsv
# usage: python3 -I crates.py <W>
import json, os, sys

W = sys.argv[1]
m = json.load(open(W + '/meta.json'))
pk = {p['name']: p for p in m['packages']}
dirs = {os.path.dirname(p['manifest_path']) for p in pk.values()}
deps = {n: {d['name'] for d in p['dependencies'] if d['name'] in pk and d.get('kind') is None} for n, p in pk.items()}


def rev(n):
    out, st = set(), [n]
    while st:
        x = st.pop()
        for k, v in deps.items():
            if x in v and k not in out:
                out.add(k)
                st.append(k)
    return out


with open(W + '/crates.tsv', 'w') as f:
    f.write('crate\tloc\ttest_loc\tdependents\tws_deps\tpath\n')
    for n, p in sorted(pk.items()):
        d = os.path.dirname(p['manifest_path'])
        loc = test = 0
        for r, ds, fs in os.walk(d):
            ds[:] = [x for x in ds if os.path.join(r, x) not in dirs and x != 'target']
            for fn in fs:
                if fn.endswith('.rs'):
                    fp = os.path.join(r, fn)
                    c = sum(1 for _ in open(fp, errors='ignore'))
                    loc += c
                    if '/tests/' in fp or fn == 'tests.rs' or fn.endswith('_tests.rs'):
                        test += c
        row = (n, loc, test, len(rev(n)), len(deps[n]), os.path.relpath(d, W + '/rust'))
        f.write('\t'.join(map(str, row)) + '\n')
