"""Processes blocked on the disk (state D) for <seconds>, each 0.25 s, by program, git's by command; and the kernel's io pressure over it."""
import collections, os, re, sys, time
span = float(sys.argv[1])
def full(): return int(re.search(r"full .*total=(\d+)", open("/proc/pressure/io").read()).group(1))
def read(p, f):
    try: return open(f"/proc/{p}/{f}", "rb").read().decode("utf8", "replace")
    except OSError: return ""
progs, gits, runs = collections.Counter(), collections.Counter(), collections.defaultdict(set)
t0, f0, n = time.time(), full(), 0
while time.time() - t0 < span:
    n += 1
    for p in filter(str.isdigit, os.listdir("/proc")):
        s = read(p, "stat")
        if not s or s.rsplit(")", 1)[1].split()[0] != "D": continue
        comm = s[s.index("(") + 1:s.rindex(")")]
        progs[comm] += 1
        if comm == "git":
            c = read(p, "cmdline").split("\0")
            c = " ".join(c)
            m = re.search(r" (ls-files|status|diff|log|rev-parse|merge-tree|cat-file|show|worktree|checkout|add|commit|gc|repack|fetch|pack-objects|rev-list|diff-index|diff-tree|for-each-ref|clone|read-tree|hash-object|merge|stash|apply|archive|grep|ls-tree)\b", c)
            k = m.group(1) if m else c[:60]
            if k == "ls-files": k += " --others" if "--others" in c else ""
            gits[k] += 1; runs[k].add(p)
    time.sleep(0.25)
wall = time.time() - t0
print(f"{time.strftime('%F %T %Z')} {wall:.0f} s, {n} samples, io full {100*(full()-f0)/1e6/wall:.0f}%, blocked samples {sum(progs.values())}")
print("programs:", progs.most_common(12)); print("git:", [(k, v, f"{len(runs[k])} runs") for k, v in gits.most_common(12)])
