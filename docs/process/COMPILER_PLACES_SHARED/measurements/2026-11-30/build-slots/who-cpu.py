"""Whose CPU it is (feature 461 T249, measured 2026-11-30): every 2 s, each live process's user + system ticks since the last look,
summed by program name, against the container's own usage over the same span (the gap is processes that lived and died between
looks). Prints the cores each program used over the run.

    python3 who-cpu.py SECONDS
"""
import collections, os, sys, time

hz = os.sysconf("SC_CLK_TCK")


def look():
    r = {}
    for d in os.listdir("/proc"):
        if d.isdigit():
            try:
                st = open(f"/proc/{d}/stat").read()
                name = st[st.index("(") + 1:st.rindex(")")]
                f = st.rsplit(")", 1)[1].split()
                r[int(d)] = (name, int(f[11]) + int(f[12]), int(f[1]))
            except (OSError, ValueError):
                pass
    return r


def cg():
    for l in open("/sys/fs/cgroup/cpu.stat"):
        if l.startswith("usage_usec"):
            return int(l.split()[1])


secs = int(sys.argv[1])
t0, u0 = time.time(), cg()
prev, tot = look(), collections.Counter()
while time.time() - t0 < secs:
    time.sleep(2)
    cur = look()
    for pid, (name, ticks, _) in cur.items():
        base = prev[pid][1] if pid in prev and prev[pid][0] == name else 0
        tot[name] += max(0, ticks - base) / hz
    prev = cur
wall, used = time.time() - t0, (cg() - u0) / 1e6
print(f"{wall:.0f} s; the container used {used / wall:.2f} cores; seen in live processes {sum(tot.values()) / wall:.2f}")
for k, v in tot.most_common(20):
    print(f"  {k:20} {v / wall:6.2f} cores")
