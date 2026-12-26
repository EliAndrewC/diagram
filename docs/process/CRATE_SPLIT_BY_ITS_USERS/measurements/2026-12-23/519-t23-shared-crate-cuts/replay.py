# 519 T23: the commits since 2026-12-20 replayed over candidate cuts of base, lane and queue (501 T90's method, counted in crates too).
# A piece is a set of path prefixes under a shared crate's src/; which pieces a crate builds on is read from the names its library holds.
# A commit makes stale the pieces it edits and, unless it edits tests alone, every crate built on one. A testkit edit reaches the crates
# whose tests turn base's `test-env` on. usage: replay.py <tree> <git> <since> <rev> [each]
import collections, statistics, sys
from model import *
T, G, S, R = sys.argv[1:5]
cr = load(T); LOG = commits(G, S, R, cr); CODE = code_commits(G, S, R)
SIZE = {c: sum(s.count("\n") for s in v["src"].values()) for c, v in cr.items()}
MODS = {c: {p.removesuffix(".rs") for p in cr[c]["src"]} for c in SHARED}
KIT = {c for c, v in cr.items() if v["kit"]}

# each library file's own dependencies and the paths it names, read once
READ = {(c, p): (set(re.findall(r"\bl7r_\w+(?=::)", strip(lib_text(p, s)))) & v["deps"], [x for x in paths(cr, c, p, lib_text(p, s)) if x[0] in SHARED])
        for c, v in cr.items() for p, s in v["src"].items() if not is_test(p)}
LEN = {(c, p): s.count("\n") for c, v in cr.items() for p, s in v["src"].items()}

def build(cut, items={}, mend=()):
    # cut: crate -> {piece: [prefix, ...]}; what no prefix takes stays in the crate. A crate not in the cut stands as its manifest says.
    pre = {c: sorted(((x, k) for k, ps in cut[c].items() for x in ps), key=lambda x: -len(x[0])) for c in cut}
    def piece(c, p):
        if c not in cut: return c
        q = p.removesuffix(".rs")
        return next((k for x, k in pre[c] if q == x or q.startswith(x + "/")), c)
    def named(c, q):
        for i in range(len(q), 0, -1):                                 # an item moved by name goes before the file that holds it
            if "/".join(q[:i]) in items.get(c, {}): return items[c]["/".join(q[:i])]
            if "/".join(q[:i]) in MODS[c]: return piece(c, "/".join(q[:i]))
        return None
    deps, why, size = collections.defaultdict(set), collections.defaultdict(set), collections.Counter()
    for c, v in cr.items():
        deps[c] |= {d for d in v["deps"] if d not in cut and c not in cut}
        for p in v["src"]:
            me = piece(c, p); size[me] += LEN[c, p]
            if is_test(p) or (p == "lib.rs" and c in cut): continue
            own, seen = READ[c, p]
            if c in cut: deps[me] |= own - set(cut)
            for k, q in seen:
                if k not in cut or not q: continue
                if q[:1] == ["testkit"]: continue                      # a test's, whatever file names it
                to = named(k, q)
                if to and to != me and (me, to) not in mend: deps[me].add(to); why[me, to].add(f"{p}: {'::'.join(q)}")
    rev = collections.defaultdict(set)
    for a, d in deps.items():
        for b in d: rev[b].add(a)
    def up(seed):
        s, st = set(seed), list(seed)
        while st:
            for y in rev[st.pop()]:
                if y not in s: s.add(y); st.append(y)
        return s
    return piece, up, size, why

def replay(cut, only=None, code=False, items={}, mend=(), data=()):
    # data: (crate, path, commits, piece): those commits' edits of that file charged to the piece, or to no crate (None: a settings file)
    piece, up, size, why = build(cut, items, mend); free = {(h, c, p): to for c, p, hs, to in data for h in hs}; n, lines, secs = [], [], []
    for h, ps in LOG:
        if only and not any(c == only for c, _ in ps) or code and h not in CODE: continue
        ps = [(c, p) for c, p in ps if (h, c, p) not in free]
        more = {to for (h2, c, p), to in free.items() if h2 == h and to}
        hit = {piece(c, p) for c, p in ps} | more; lib = {piece(c, p) for c, p in ps if not is_test(p)} | more
        kit = KIT if any(c == "l7r_base" and p.startswith("testkit") for c, p in ps) else set()
        al = up(lib) | hit | kit
        n.append(len(al)); lines.append(sum(size[x] for x in al)); secs.append(sum(sec(x if x in cr else "", size[x]) for x in al))
    return n, lines, secs

if __name__ == "__main__":
    exec(open(os.path.join(os.path.dirname(os.path.abspath(__file__)), "cuts.py")).read())
    if sys.argv[5:] == ["each"]:
        for c in SHARED:
            cut = {c: {m: [m] for m in each_of(cr, c)}}; piece, up, size, _ = build(cut); ed = collections.Counter(); co = collections.Counter()
            for h, ps in LOG:
                for m in {piece(k, p) for k, p in ps if k == c and not is_test(p)}: ed[m] += 1; co[m] += h in CODE
            print(f"## {c}: today {len(build({})[1]({c})) - 1} crates above it; each module alone, the crates above it (modules of its own that it is knotted with or under)")
            for m in sorted(cut[c], key=lambda m: -ed[m]):
                a = up({m}) - {m}; own = sorted(a & set(cut[c]))
                print(f"  {m}: {size[m]} lines, {ed[m]} commits ({co[m]} of them code), {len(a - set(cut[c]))} crates above; its own: {' '.join(x.split('/')[-1] for x in own[:9])}{' ...' if len(own) > 9 else ''}")
        sys.exit()
    print(f"since {S} at {R}: {len(LOG)} commits to rust/, {len([h for h, _ in LOG if h in CODE])} that change code; {len(cr)} crates")
    now = {}
    for only in (None, *SHARED):
        for code in (False, True):
            r = now[only, code] = replay({}, only, code); q = statistics.quantiles(r[0], n=4)
            print(f"today, {only or 'every commit'}{', code alone' if code else ''}: {len(r[0])} commits, crates stale quartiles {q}, mean {statistics.mean(r[0]):.1f}, total {sum(r[0])}; {sum(r[1])/1e6:.2f} M lines; {sum(r[2])/3600:.1f} h modeled")
    for name, spec in CUTS.items():
        cut, opt = spec["cut"], {k: v for k, v in spec.items() if k != "cut"}
        piece, up, size, why = build(cut, opt.get("items", {}), opt.get("mend", ())); c0 = next(iter(cut), None); own = [x for x in size if x not in cr] + list(cut)
        cyc = [(a, b) for a in own for b in own if a < b and b in up({a}) and a in up({b})]
        print(f"\n== {name}\n   " + "; ".join(f"{x} {size[x]/1000:.1f}k, {len(up({x})) - 1} above" for x in own))
        for only in (None, *([c0] if len(cut) == 1 and not opt.get('data') else [])):
            for code in (False, True):
                a, b = now[only, code], replay(cut, only, code, **opt)
                print(f"   {only or 'every commit'}{', code alone' if code else ''}: crates stale median {statistics.median(b[0]):g} (was {statistics.median(a[0]):g}), mean {statistics.mean(b[0]):.1f} (was {statistics.mean(a[0]):.1f}); saved {sum(a[0]) - sum(b[0])} crate builds, {(sum(a[1]) - sum(b[1]))/1e6:.2f} M lines ({100 * (1 - sum(b[1]) / sum(a[1])):.1f}%), {(sum(a[2]) - sum(b[2]))/3600:.2f} h modeled; {sum(y < x for x, y in zip(a[1], b[1]))} commits lighter")
        for a, b in cyc if len(cyc) < 7 else ():  print(f"   CYCLE {a} <-> {b}")
        if len(cyc) >= 7: print(f"   {len(cyc)} pairs of modules in cycles: not buildable")
        elif cyc:
            for (a, b), w in sorted(why.items(), key=lambda x: len(x[1])):
                if any({a, b} == set(e) for e in cyc): print(f"     {a} -> {b}: {len(w)}: " + " | ".join(sorted(w)[:8]))
