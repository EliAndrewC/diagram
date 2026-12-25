# S157: the builders' own builds, as logged, laid over the crates as they stand and over candidate cuts. Nothing is compiled.
# A build makes stale each crate its named crates need whose files, or whose dependencies' files, changed since that tree last built it.
# usage: import; load_all(tree, git, phase.jsonl, since)
import bisect, collections, datetime, functools, json, os, re, subprocess, sys
import model
from model import is_test, lib_text, names, strip, sec
EIGHT = "l7r_check_rounds l7r_records l7r_hooks l7r_tree_walk l7r_lane l7r_lane_facts l7r_event_log l7r_base".split()
ts = lambda x: datetime.datetime.fromisoformat(x.replace("Z", "+00:00")).timestamp()

class World:
    def __init__(w, tree, git, log, since):
        w.git = git; w.cr = cr = model.load(tree)
        w.files = {c: {p: s for p, s in v["src"].items()} for c, v in cr.items()}
        w.dirs = sorted(((v["dir"], c) for c, v in cr.items()), key=lambda x: -len(x[0]))
        w.bydir = {v["dir"]: c for c, v in cr.items()}
        w.dev = {}
        for c, v in cr.items():
            t = open(f"{tree}/{v['dir']}/Cargo.toml").read(); d = t.partition("[dev-dependencies]")[2]
            w.dev[c] = set(re.findall(r"(?m)^(l7r_\w+)\s*=", d)) - {c}
        w.src_of = {}; w.exports()
        w.refs = {(c, p): w.read(c, p, lib_text(p, s) if not is_test(p) else s) for c, fs in w.files.items() for p, s in fs.items()}
        w.irefs = {(c, p): w.read(c, p, s[len(lib_text(p, s)):]) for c, fs in w.files.items() for p, s in fs.items() if not is_test(p)}
        w.lib = {(c, p): 0 if is_test(p) else lib_text(p, s).count("\n") for c, fs in w.files.items() for p, s in fs.items()}
        w.all = {(c, p): s.count("\n") for c, fs in w.files.items() for p, s in fs.items()}
        w.builds(log, since)
    def file_of(w, c, q):                       # the file a path's longest module prefix names, and the item after it
        mods = w.files[c]
        for i in range(len(q), 0, -1):
            k = "/".join(q[:i])
            for f in (k + ".rs", k + "/mod.rs"):
                if f in mods: return f, q[i:]
        return ("lib.rs" if "lib.rs" in mods else "main.rs"), q
    def exports(w):                             # `pub use` names of each library file, followed when a path goes through them
        w.pub = {}
        for c, fs in w.files.items():
            for p, s in fs.items():
                if is_test(p): continue
                t = strip(lib_text(p, s)); m = re.findall(r"(?s)\bpub(?:\([^)]*\))?\s+use\s+([^;]+);", t)
                if not m: continue
                d = {}
                for path, n in names("".join(f"use {x};" for x in m))[0]:
                    d.setdefault("*" if n == "*" else n, []).append(path)
                w.pub[c, p] = d
    def whole(w, c, p, q):
        parts = [] if p in ("lib.rs", "main.rs") else p.removesuffix(".rs").removesuffix("/mod").split("/")
        if q[0].startswith("l7r_") and q[0] in w.files: return q[0], q[1:]
        if q[0] == "crate": return c, q[1:]
        if q[0] == "self": return c, parts + q[1:]
        if q[0] == "super":
            n = next((i for i, x in enumerate(q) if x != "super"), len(q)); return c, parts[:max(0, len(parts) - n)] + q[n:]
        k = "/".join(parts + q[:1])
        if k + ".rs" in w.files[c] or k + "/mod.rs" in w.files[c]: return c, parts + q
        return None
    def land(w, c, q, depth=0):                 # where a path ends once re-exports are followed: a set of (crate, file, item)
        f, rest = w.file_of(c, q)
        if depth < 6 and rest and (c, f) in w.pub:
            d = w.pub[c, f]; out = set()
            for path in d.get(rest[0], []):
                x = w.whole(c, f, path.split("::"))
                if x: out |= w.land(x[0], x[1] + rest[1:], depth + 1)
            if out: return out
            if not re.search(r"\b(fn|struct|enum|trait|type|const|static|mod|macro_rules!)\s+(mut\s+)?" + re.escape(rest[0]) + r"\b", w.files[c][f]):
                for path in d.get("*", []):
                    x = w.whole(c, f, path.split("::")[:-1])
                    if x and re.search(r"\b" + re.escape(rest[0]) + r"\b", w.files[x[0]].get(w.file_of(*x)[0], "")): return w.land(x[0], x[1] + rest, depth + 1)
        return {(c, f, rest[0] if rest else "")}
    def read(w, c, p, text):
        uses, others = names(text); by, out = {}, set()
        def add(x):
            if x: out.update(w.land(*x))
        for path, n in uses:
            q = path.split("::"); g = q[-1] == "*"; x = w.whole(c, p, q[:-1] if g else q)
            if not x: continue
            by[n] = x
            f, rest = w.file_of(*x)
            if rest or g or not x[1]: add(x) if x[1] else None
        for path in others:
            q = path.split("::"); x = by.get(q[0])
            x = (x[0], x[1] + q[1:]) if x else w.whole(c, p, q)
            add(x)
        return {(a, f, i) for a, f, i in out if (a, f) != (c, p)}
    # ---- the builds
    @functools.cache
    def reflog(w, tree):
        out = []
        for l in open(f"{w.git}/worktrees/{tree}/logs/HEAD"):
            h, _, m = l.rstrip("\n").partition("\t"); f = h.split(); out.append((int(f[-2]), f[0], f[1], m))
        return out
    @functools.cache
    def diff(w, a, b):
        if a == b: return ()
        r = subprocess.run(["git", "-C", w.git, "diff", "--name-only", "--no-renames", a, b, "--", "rust"], capture_output=True, text=True)
        return tuple(sorted(filter(None, map(w.home, r.stdout.split()))))
    @functools.cache
    def home(w, p):                             # the crate and file that hold a path now
        if not p.endswith(".rs"): return None
        for d, c in w.dirs:
            if p.startswith(d + "/"):
                q = p[len(d) + 1:]
                if q.startswith("src/") and q[4:] in w.files[c]: return c, q[4:]
                if not q.startswith("src/"): return c, "tests/" + q
                break
        if "/src/" in p:
            q = p.split("/src/", 1)[1]; now = [c for c in w.files if q in w.files[c]]
            if len(now) == 1: return now[0], q
        for d, c in w.dirs:
            if p.startswith(d + "/"): return c, "gone.rs" if not is_test(p) else "tests/gone.rs"
        return None
    def builds(w, log, since):
        L, waits = [], collections.defaultdict(list)
        for l in open(log):
            if '"build"' not in l and '"slot-wait"' not in l: continue
            d = json.loads(l)
            if d["t0"] < since: continue
            if d["step"] == "slot-wait": waits[d.get("sid"), d.get("run"), d.get("clone")].append((ts(d["t0"]), ts(d["t1"])))
            elif d["step"] == "build" and d.get("make") in ("builder-checks", "rust-test") and re.search(r"/b\d+$", d.get("clone", "")): L.append(d)
        w.B, w.gone, seen = [], 0, set()
        for d in sorted(L, key=lambda d: d["t0"]):
            k = (d["t0"], d["clone"]);
            if k in seen: continue
            seen.add(k); a, b = ts(d["t0"]), ts(d["t1"]); tree = d["clone"].split("/")[-1]
            roots = {w.bydir.get(x.rstrip("/")) for x in d.get("crates") or []} - {None}
            if not roots or not os.path.exists(f"{w.git}/worktrees/{tree}/logs/HEAD"): w.gone += 1; continue
            rl = w.reflog(tree); i = bisect.bisect_right([x[0] for x in rl], a) - 1
            nxt = next((x for x in rl[i + 1:i + 12] if x[3].startswith("commit") and "merge" not in x[3][:16] and x[0] - a < 6 * 3600), None)
            own = w.diff(nxt[1], nxt[2]) if nxt else ()
            wait = sum(max(0, min(y, b) - max(x, a)) for x, y in waits.get((d.get("sid"), d.get("run"), d["clone"]), []))
            w.B.append(dict(tree=tree, a=a, roots=frozenset(roots), head=rl[i][2], own=own, min=(b - a - wait) / 60, compiled=d.get("compiled"), code=d.get("code"), day=d["t0"][:10]))

def graph(w, cut):
    # cut: crate -> {piece: set of files}; the rest stays. Returns piece(file), deps, dev deps, seconds, and the library names that cross each way
    at = {(c, f): k for c, ks in cut.items() for k, fs in ks.items() for f in fs}
    piece = lambda c, f: at.get((c, f), c)
    dep, dev, size, why = collections.defaultdict(set), collections.defaultdict(set), collections.Counter(), collections.defaultdict(set)
    for c, v in w.cr.items():
        dep[c] |= {d for d in v["deps"] if d not in EIGHT and d in w.cr}; dev[c] |= {d for d in w.dev[c] if d not in EIGHT and d in w.cr}
        named = set()
        for f in w.files[c]:
            me = piece(c, f); size[me] += w.lib[c, f]; tst = is_test(f)
            for a, g, i in w.refs[c, f]:
                if a != c and a not in v["deps"] and a not in w.dev[c]: continue
                named.add(a); to = piece(a, g)
                if to == me or (a not in EIGHT): continue
                if f == "lib.rs" and c in EIGHT and a == c: continue
                if tst or g.startswith("testkit"): dev[me].add(to)
                else: dep[me].add(to); why[me, to].add((f, g, i))
            for a, g, i in () if tst else w.irefs[c, f]:
                if a in EIGHT and piece(a, g) != me: dev[me].add(piece(a, g))
        for d in (v["deps"] & set(EIGHT)) - named: dep[c].add(d)
    return piece, dep, dev, size, why

def replay(w, cut, split=False):
    piece, dep, dev, size, why = graph(w, cut)
    @functools.cache
    def below(x):
        s, st = {x}, [x]
        while st:
            for y in dep[st.pop()]:
                if y not in s: s.add(y); st.append(y)
        return frozenset(s)
    @functools.cache
    def closure(roots):
        s = set()
        for r in roots:
            s |= below(r)
            for d in dev[r]: s |= below(d)
        return frozenset(s)
    @functools.cache
    def moved(a, b, own):
        fs = w.diff(a, b) + own
        return frozenset(piece(c, f) for c, f in fs if not is_test(f)), frozenset(piece(c, f) for c, f in fs)
    parts = {c: [c] + list(ks) for c, ks in cut.items()}
    @functools.cache
    def rooted(roots, own):                      # a check of a cut crate names the pieces the work edits
        out = set()
        for r in roots:
            if r in parts:
                e = {piece(c, f) for c, f in own if c == r}; out |= e or {r}
            else: out.add(r)
        return frozenset(out)
    last, rows = {}, []
    for b in w.B:
        roots = rooted(b["roots"], b["own"]); cl = closure(roots); stale = set(); t = b["tree"]
        for x in cl:
            h = last.get((t, x))
            if h is None: stale.add(x); continue
            # an own edit is charged at the first build that holds it, and after that only to the crates the build names
            h, had = h; lib, every = moved(h, b["head"], b["own"] if had != b["own"] else tuple(f for f in b["own"] if piece(*f) in roots))
            if lib & below(x) or x in roots and (every & {x} or lib & closure(frozenset([x]))): stale.add(x)
        rows.append((sum(sec(c_of(x, cut), size[x]) for x in stale), len(stale), stale))
        if b["code"] in (0, None):
            for x in cl: last[t, x] = b["head"], b["own"]
    return rows

def c_of(x, cut): return next((c for c, ks in cut.items() if x in ks), x)

def saved(w, base, new):                          # build minutes saved: each build's own minutes, by the share of its modeled seconds
    out = collections.Counter()
    for b, o, n in zip(w.B, base, new):
        if o[0] > 0 and b["compiled"] != 0: out[b["day"]] += b["min"] * (o[0] - n[0]) / o[0]
    return sum(out.values()), out
