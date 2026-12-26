crates = sorted(G['gate_closure'], key=len, reverse=True)
ALL = set(G['gate_closure'])
rdeps = {c: set() for c in ALL}
for c, ds in G['deps'].items():
    for x in ds:
        if x in rdeps: rdeps[x].add(c)
def up(cs):
    out, todo = set(cs), list(cs)
    while todo:
        for r in rdeps.get(todo.pop(), ()):
            if r not in out: out.add(r); todo.append(r)
    return out
def keyed(f):
    return not (f.endswith('.md') or f.endswith('tests.rs') or '/tests/' in f or '/guide/' in f)
def crates_of(fs):
    ch = set()
    for f in fs:
        if not keyed(f): continue
        for c in crates:
            if f.startswith(c + '/'): ch.add(c); break
    return ch
