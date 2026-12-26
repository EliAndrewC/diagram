"""502 T37: counts the scans sample.py wrote (its TSV the first argument) as T21's count.py does, but keeps what that one drops:
`git --no-optional-locks status`, last-run.sh's scan since T21. A scan limited to named paths, a status that looks for no new file and
one correctness-tier run (`make check-tier`; its start and end, in epoch seconds, the second and third arguments) are told apart. The TSV's sixth field, where there, is the chain above the eighth."""
import collections, re, sys
rows = [l.rstrip("\n").split("\t") for l in open(sys.argv[1])]
rows = [r for r in rows if len(r) >= 5]
print(len(rows), "rows over", round((float(rows[-1][0]) - float(rows[0][0])) / 60, 1), "min")
def kind(cmd):
    if "--others" in cmd:
        return "ls-files --others, named paths" if re.search(r" -- +\S", cmd) else "ls-files --others, whole tree"
    if re.search("uall|files=all", cmd): return "status, every file"
    if re.search("-uno|files=no( |$)", cmd): return "status, no untracked"
    return "status"
def who(cmd, chain):
    if "alternateRefs" in cmd: return "Claude Code itself"
    for up in chain.split(" <- "):
        if "last-run.sh" in up and "l7r-gate.sh" not in up: return "last-run.sh"
        if "l7r-gate.sh" in up and up.startswith("bash"): return "l7r-gate.sh"
        m = re.search(r"/l7r-(gate|rust|guard)\S* (\S+(?: [a-z-]+)?)", up)
        if m: return "l7r-" + m.group(1) + " " + m.group(2)
        if "/deps/" in up: return "a test on the tree"
    return "a session's shell"
def table(title, some, key):
    n, t, top = collections.Counter(), collections.Counter(), collections.Counter()
    for r in some:
        k = key(r); n[k] += 1; t[k] += float(r[1]); top[k] = max(top[k], float(r[1]))
    print("\n" + title)
    for k in sorted(n, key=lambda k: -t[k]): print("|", " | ".join(k), f"| {n[k]} | {t[k]/60:.1f} | {top[k]:.0f} |")
tests = [r for r in rows if "/tmp/" in r[2] or "/tmp/" in r[3]]
real = [r for r in rows if r not in tests]
print("tests' own repositories, left out:", len(tests), "scans,", round(sum(float(r[1]) for r in tests) / 60, 1), "min")
table("by kind", real, lambda r: (kind(r[3]),))
table("by kind and program", real, lambda r: (kind(r[3]), who(r[3], r[4])))
in_gate = lambda r: "check-tier" in "".join(r[4:]) or "/.worktrees/check" in r[2]
lo, hi = (float(x) for x in sys.argv[2:4]) if len(sys.argv) > 3 else (0, 1e12)
within = lambda r: lo <= float(r[0]) <= hi
gate = [r for r in real if in_gate(r) and within(r)]
print("tests' own repositories under the gate run:", sum(in_gate(r) and within(r) for r in tests))
table("the correctness tier (make check-tier)", gate, lambda r: (r[2], kind(r[3]), who(r[3], r[4])))
print("dropped by T21's count.py for `no-optional`:", sum("no-optional" in r[3] for r in real))
