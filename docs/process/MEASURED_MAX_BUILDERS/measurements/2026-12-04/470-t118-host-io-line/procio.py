"""470 T118: who writes and reads the disk, live - every EVERY s for SECONDS, each process's /proc/<pid>/io read_bytes and
write_bytes deltas (the bytes that reached the block layer) and cancelled_write_bytes, booked to its comm and its clone (the cwd's
/diagram/.worktrees/<name>, /diagram/.clones/<name>, /tmp/<name>, or other), beside /proc/pressure/io's full avg10 at each look.
A process seen once is booked from its first look on (its earlier bytes are not this window's). A reaped child's whole io is added
to its parent's counters (the kernel's wait_task_zombie), so a vanished process's last-seen counters are taken off its parent's
delta: what is left on the parent is its own bytes and its children's unseen tails. PID 1 (tini) is booked the orphans it reaps.

python3 -I procio.py SECONDS EVERY > procio.txt
"""
import collections, os, re, sys, time

secs, every = int(sys.argv[1]), float(sys.argv[2])

def where(pid):
    try:
        cwd = os.readlink(f"/proc/{pid}/cwd")
    except OSError:
        return "?"
    m = re.match(r"(/diagram/\.worktrees/[^/]+|/diagram/\.clones/[^/]+|/tmp/[^/]+|/diagram)", cwd)
    return m.group(1).replace("/diagram/.worktrees/", "") if m else "other"

def look():
    out = {}
    for p in os.listdir("/proc"):
        if not p.isdigit():
            continue
        try:
            io = dict(l.split(": ") for l in open(f"/proc/{p}/io").read().split("\n") if ": " in l)
            comm = open(f"/proc/{p}/comm").read().strip()
            stat = open(f"/proc/{p}/stat").read().rsplit(")", 1)[1].split()
            start, ppid = stat[19], stat[1]
        except (OSError, ValueError, IndexError):
            continue
        out[(p, start)] = (comm, where(p), int(io["read_bytes"]), int(io["write_bytes"]), int(io["cancelled_write_bytes"]), ppid)
    return out

def psi():
    for l in open("/proc/pressure/io"):
        if l.startswith("full"):
            return float(l.split()[1].split("=")[1])

prev = look()
tot = collections.Counter()
hot = collections.Counter()
looks, hotlooks, pressures = 0, 0, []
end = time.time() + secs
while time.time() < end:
    time.sleep(every)
    cur = look()
    p = psi()
    pressures.append(p)
    looks += 1
    hotlooks += p > 20
    gone = collections.defaultdict(lambda: [0, 0, 0])
    for k, v in prev.items():
        if k not in cur:
            for i in range(3):
                gone[v[5]][i] += v[2 + i]
    for k, (comm, w, rb, wb, cw, _) in cur.items():
        if k in prev:
            _, _, rb0, wb0, cw0, _ = prev[k]
            g = gone.get(k[0], (0, 0, 0))
            d = (rb - rb0 - g[0], wb - wb0 - g[1], cw - cw0 - g[2])
            for i, v in enumerate(d):
                tot[(comm, w, i)] += v
                if p > 20:
                    hot[(comm, w, i)] += v
    prev = cur

MB = 1 << 20
print(f"looks {looks} every {every} s; io full avg10 median {sorted(pressures)[len(pressures) // 2]:.1f}%, max {max(pressures):.1f}%, looks over 20%: {hotlooks}")
for label, c in (("whole window", tot), ("looks with io full avg10 over 20%", hot)):
    print(f"\n{label}: MiB written (net of cancelled) and read, by comm and clone, top 25 by written")
    keys = {(a, b) for a, b, _ in c}
    rows = sorted(((c[(a, b, 1)] - c[(a, b, 2)]) / MB, c[(a, b, 0)] / MB, a, b) for a, b in keys)
    allw = sum(r[0] for r in rows); allr = sum(r[1] for r in rows)
    print(f"  all: written {allw:.0f} MiB, read {allr:.0f} MiB")
    for w, r, a, b in sorted(rows, reverse=True)[:25]:
        print(f"  {w:9.1f} {r:9.1f}  {a:18} {b}")
    byw = collections.Counter()
    for w, r, a, b in rows:
        byw[b] += w
    print("  written by clone: " + ", ".join(f"{b} {v:.0f}" for b, v in byw.most_common(10)))
