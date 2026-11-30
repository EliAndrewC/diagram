"""A live second-by-second record of the build slots against the cores and memory (feature 461 T249, measured 2026-11-30).

Every second: the wide slots and the lane held (a slot file open by any process), the container's CPU (cgroup cpu.stat
usage_usec, as cores used over the second), the host's (/proc/stat: cores not idle or iowait, the GM's other container included),
CPU pressure (cgroup cpu.pressure some, share of the second), the container's anonymous memory (memory.stat anon), the host's
MemAvailable, and rustc / clippy-driver processes. Waiters are joined later from the slot-wait Phase lines.

    python3 live.py OUT SECONDS
"""
import json, os, sys, time

out, secs = open(sys.argv[1], "w"), int(sys.argv[2])
home = os.path.expanduser("~/.cache/l7r-build-slots")


def cg(name, key):
    for l in open(f"/sys/fs/cgroup/{name}"):
        p = l.split()
        if p[0] == key:
            return int(p[1])


def pressure():
    for l in open("/sys/fs/cgroup/cpu.pressure"):
        if l.startswith("some"):
            return int(l.split("total=")[1])


def host():
    p = [int(x) for x in open("/proc/stat").readline().split()[1:]]
    return sum(p), p[3] + p[4]


def avail():
    for l in open("/proc/meminfo"):
        if l.startswith("MemAvailable:"):
            return int(l.split()[1]) * 1024


prev = None
end = time.time() + secs
while time.time() < end:
    t = time.time()
    held = set()  # a slot file any process has open: its holder and the children it started (a waiter's `flock -n` look opens one
    # for an instant); /proc/locks names overlay inodes that do not match the files' here
    for d in os.listdir("/proc"):
        if not d.isdigit():
            continue
        try:
            for fd in os.listdir(f"/proc/{d}/fd"):
                tgt = os.readlink(f"/proc/{d}/fd/{fd}")
                if tgt.startswith(home):
                    held.add(os.path.basename(tgt))
        except OSError:
            pass
    n = {"rustc": 0, "clippy-driver": 0}
    for d in os.listdir("/proc"):
        if d.isdigit():
            try:
                c = open(f"/proc/{d}/comm").read().strip()
            except OSError:
                continue
            if c in n:
                n[c] += 1
    cur = (t, cg("cpu.stat", "usage_usec"), pressure(), *host())
    if prev:
        dt = cur[0] - prev[0]
        tot = cur[3] - prev[3]
        out.write(json.dumps(dict(t=round(t, 2), wide=sum(1 for k in held if k.startswith("slot-")),
                                  lane=sum(1 for k in held if k.startswith("small-")),
                                  cores=round((cur[1] - prev[1]) / 1e6 / dt, 2),
                                  host_cores=round(22 * (1 - (cur[4] - prev[4]) / tot), 2) if tot else None,
                                  cpu_some=round((cur[2] - prev[2]) / 1e6 / dt, 3),
                                  anon=cg("memory.stat", "anon"), avail=avail(), **n)) + "\n")
        out.flush()
    prev = cur
    time.sleep(max(0, 1 - (time.time() - t)))
