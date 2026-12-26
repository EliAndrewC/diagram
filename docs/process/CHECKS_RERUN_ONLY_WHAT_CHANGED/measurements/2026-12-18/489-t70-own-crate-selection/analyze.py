# The seconds an own-crate selection would save and the reds it would miss: python3 -I analyze.py <scratch dir> [<alive dir>], from the
# tree's root, after replay.py. Reads runs.tsv, reds-changes.tsv and <scratch>/sel/; <alive dir> (the kept per-test times of runs past
# 30 s, l7r-events/alive) is read once into weights.tsv, which a later run reads in its place.
#
# Two policies: RULE, the task line's (the whole crate where the delta touches a test helper, a manifest, build.rs or tests/), and CLOSED
# (a changed helper closed over like any function; the whole crate only for a manifest, build.rs or tests/). Under both a changed line the
# selector cannot name (ERR) runs every named crate whole, and a crate's declared readers of the tree always run.
#
# NAMED RULE and NAMED are RULE and CLOSED over the replay of `NAMED=1` (<scratch>/named/): the lines inside a `use` of several lines and the attributes
# above a `use` or a field named, so that they run nothing whole. A run of a crate its change did not touch is the dependents' step's
# fallback (477 T326: a line it cannot name runs every dependent whole), told apart below.
#
# A selected run's wall is modeled: w x ideal(selected) / ideal(all), ideal(s) = max(the longest test of s, the sum of s / 22 cores).
import collections, glob, hashlib, os, re, statistics, sys

R, S = os.path.dirname(os.path.abspath(__file__)), sys.argv[1]
CORES = 22
if len(sys.argv) > 2:
    best = {}
    for p in glob.glob(sys.argv[2] + "/*"):
        t = open(p, errors="replace").read()
        m = re.match(r"\d+-(rust.*)-\d+\.txt", os.path.basename(p))
        n = re.findall(r"^test (\S+) .*<([\d.]+)s>", t.split("per-test times", 1)[-1], re.M)
        if m and len(n) > len(best.get(m[1], ("", []))[1]) and "per-test times" in t:
            best[m[1]] = (os.path.basename(p), n)
    with open(R + "/weights.tsv", "w") as o:
        for c, (p, n) in sorted(best.items()):
            for t, s in n:
                print(c, p, t, s, sep="\t", file=o)
W = collections.defaultdict(dict)
for l in open(R + "/weights.tsv"):
    c, _, t, s = l.rstrip("\n").split("\t")
    W[c][t] = float(s)


def ideal(crate, tests):
    w = W.get(crate.replace("/", "-"))
    if not w:
        return len(tests) or 1e-9  # no per-test record: by the count of tests
    tail = min(w.values()) if len(w) > 400 else statistics.median(w.values())  # a cut record lost its quickest tests
    s = [w.get(t, tail) for t in tests]
    return max(max(s, default=0), sum(s) / CORES) or 1e-9


class Sel:
    def __init__(self, commit, crates, at="sel"):
        self.err, self.m, self.s, self.h, self.t = False, set(), set(), [], collections.defaultdict(dict)
        for l in open(f"{S}/{at}/{commit}+{hashlib.md5(crates.encode()).hexdigest()[:8]}.txt"):
            w = l.split()
            if w[0] == "ERR":
                self.err = True
            elif w[0] == "M":
                self.m.add(w[1])
            elif w[0] == "S":
                self.s.add(w[1])
            elif w[0] == "H":
                self.h.append(w[1] if len(w) > 1 else "")
            elif w[0] in "TRU" and len(w) == 3:
                self.t[w[1]][w[2]] = w[0]

    def whole(self, crate, policy):
        if self.err or crate in self.m:
            return True
        own = self.t.get(crate, {})
        return policy.endswith("RULE") and crate in self.s and any(t.startswith(h + "::") for h in self.h for t in own)

    def ratio(self, crate, policy):
        own = self.t.get(crate)
        if not own or self.whole(crate, policy):
            return 1.0
        pick = [t for t, k in own.items() if k != "U"]
        return min(1.0, ideal(crate, pick) / ideal(crate, list(own))) if pick else 0.0


rows, skipped = [], 0.0
for l in open(R + "/runs.tsv"):
    t0, f, t, b, crate, w, code, c, cs = l.rstrip("\n").split("\t")
    if not c:
        skipped += float(w)
        continue
    rows.append((t0 + b, f"{f} {t}", crate, float(w), {"sel": Sel(c, cs), "named": Sel(c, cs, "named")}))
print(f"runs {len(rows)}, {sum(r[3] for r in rows):.0f} s; no commit found for {skipped:.0f} s")
own = lambda r: r[2] in r[4]["sel"].s | r[4]["sel"].m
print(f"  of changed crates {sum(map(own, rows))} runs, {sum(r[3] for r in rows if own(r)):.0f} s; of crates the change did not touch {sum(not own(r) for r in rows)} runs, {sum(r[3] for r in rows if not own(r)):.0f} s")
for policy in ("RULE", "CLOSED", "NAMED RULE", "NAMED"):
    by, calls, whole = collections.defaultdict(lambda: [0, 0.0, 0.0]), collections.defaultdict(list), 0.0
    unchanged = 0.0
    for call, task, crate, w, sel in rows:
        sel = sel["named" if policy.startswith("NAMED") else "sel"]
        r = sel.ratio(crate, policy)
        v = by[crate if crate in sel.s | sel.m else "untouched crates (the fallback)"]
        v[0] += 1
        v[1] += w
        v[2] += w * (1 - r)
        whole += w if r == 1.0 else 0
        unchanged += w * (1 - r) if crate not in sel.s | sel.m else 0
        calls[call].append((w, w * r))
    saved = sum(v[2] for v in by.values())
    wall = sum(max(x[0] for x in v) for v in calls.values())
    left = sum(max(x[1] for x in v) for v in calls.values())
    print(f"\n{policy}: saved {saved:.0f} s of crate time, {unchanged:.0f} of it in crates the change did not touch; still whole {whole:.0f} s")
    print(f"  by call ({len(calls)} calls, crates run at once): wall {wall:.0f} s -> {left:.0f} s, saved {wall - left:.0f} s")
    for c, v in sorted(by.items(), key=lambda x: -x[1][1])[:9]:
        print(f"  {c}: {v[0]} runs, {v[1]:.0f} s, saved {v[2]:.0f} s ({100 * v[2] / v[1]:.0f}%)")

for at_, label in (("sel", "today's selector"), ("named", "NAMED")):
    print("\nREDS, " + label + ": each failing test against its change's selection")
    n = collections.Counter()
    for l in open(R + "/reds-changes.tsv"):
        kind, at, c, crate, tests = l.rstrip("\n").split("\t")
        if not c:
            n[kind, "no commit found"] += 1
            continue
        sel = Sel(c, crate, at_)
        for t in tests.split(","):
            own = [(cr, ts[t]) for cr, ts in sel.t.items() if t in ts]
            if sel.err:
                k = "run whole (a line the selector cannot name)"
            elif not own:
                k = "in no crate the change touched (or not in the commit)"
            else:
                cr, v = own[0]
                k = {"T": "reached", "R": "a declared reader, always run"}.get(v)
                if not k:
                    k = "MISSED by CLOSED, RULE runs the crate whole" if sel.whole(cr, "RULE") and not sel.whole(cr, "CLOSED") else "run whole" if sel.whole(cr, "CLOSED") else "MISSED by both"
            n[kind, k] += 1
            if "MISSED" in k:
                print(" ", kind, at, c, own[0][0], t, "-", k)
    for k, v in sorted(n.items()):
        print(f"  {'builder' if k[0] == 'B' else 'tier'}: {k[1]}: {v}")
