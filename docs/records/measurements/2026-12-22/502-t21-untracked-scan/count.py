"""Counts the scans sample.py wrote (its TSV the first argument) by the program that asked: count, minutes, the longest."""
import re, sys, collections
rows = [l.rstrip("\n").split("\t") for l in open(sys.argv[1])]
rows = [r for r in rows if len(r) >= 5]
print(len(rows), "rows over", round((float(rows[-1][0]) - float(rows[0][0])) / 60, 1), "min")
def who(r):
    cwd, cmd, chain = r[2], r[3], r[4]
    if "/tmp/" in cwd or "/tmp/" in cmd or "502-t21" in chain or "unormal" in cmd or "no-optional" in cmd or "/usr/bin/time" in chain:
        return None  # a test's own repository, or this measurement's own calls
    kind = "ls-files --others" if "--others" in cmd else "status, every file" if re.search("uall|files=all", cmd) else "status"
    ups = chain.split(" <- ")
    for up in ups:
        if "last-run.sh" in up and "l7r-gate.sh" not in up: return kind, "last-run.sh"
        if "l7r-gate.sh" in up and up.startswith("bash"): return kind, "l7r-gate.sh"
        m = re.search(r"/l7r-(gate|rust|guard)\S* (\S+(?: [a-z-]+)?)", up)
        if m: return kind, "l7r-" + m.group(1) + " " + m.group(2)
        if "/deps/" in up: return kind, "a test on the tree"
    return kind, "a session's shell"
n, t, top = collections.Counter(), collections.Counter(), collections.Counter()
for r in rows:
    w = who(r)
    if w: n[w] += 1; t[w] += float(r[1]); top[w] = max(top[w], float(r[1]))
for k in sorted(n, key=lambda k: -t[k]): print(f"| {k[0]} | {k[1]} | {n[k]} | {t[k]/60:.1f} | {top[k]:.0f} |")
for kind in sorted({k[0] for k in n}): print(kind, sum(v for k, v in n.items() if k[0] == kind), round(sum(v for k, v in t.items() if k[0] == kind) / 60, 1))
