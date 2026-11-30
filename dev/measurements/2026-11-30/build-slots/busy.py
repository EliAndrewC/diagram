"""How many cores one build keeps busy, and its memory (feature 461 T249, measured 2026-11-30).

Runs a command and every 0.2 s walks its process tree in /proc: the threads RUNNING (state R) - the cores it occupies at that
instant -, the rustc / clippy-driver / linker processes, and the anonymous memory (RssAnon) summed. At the end it prints the
command's CPU seconds (user + system of every reaped descendant, getrusage) over its wall seconds, and writes each sample as a
JSON line to OUT, so the caller joins it with the run's Phase lines (slot-wait out, tool-build / build / test apart).

    python3 busy.py OUT -- <command...>
"""
import json, os, resource, subprocess, sys, time

out = open(sys.argv[1], "w")
cmd = sys.argv[sys.argv.index("--") + 1:]
t0 = time.time()
p = subprocess.Popen(cmd)


def tree(root):
    kids = {}
    for d in os.listdir("/proc"):
        if not d.isdigit():
            continue
        try:
            st = open(f"/proc/{d}/stat").read()
            ppid = int(st.rsplit(")", 1)[1].split()[1])
            kids.setdefault(ppid, []).append(int(d))
        except (OSError, IndexError, ValueError):
            pass
    seen, todo = [], [root]
    while todo:
        x = todo.pop()
        seen.append(x)
        todo += kids.get(x, [])
    return seen


while p.poll() is None:
    run = anon = 0
    names = {}
    for pid in tree(p.pid):
        try:
            comm = open(f"/proc/{pid}/comm").read().strip()
            for l in open(f"/proc/{pid}/status"):
                if l.startswith("RssAnon:"):
                    anon += int(l.split()[1]) * 1024
            for t in os.listdir(f"/proc/{pid}/task"):
                st = open(f"/proc/{pid}/task/{t}/stat").read()
                if st.rsplit(")", 1)[1].split()[0] == "R":
                    run += 1
            names[comm] = names.get(comm, 0) + 1
        except OSError:
            pass
    out.write(json.dumps(dict(t=round(time.time(), 2), running=run, anon=anon, procs={k: v for k, v in names.items() if k in ("rustc", "clippy-driver", "cc", "ld", "ld.lld", "rust-lld", "cargo")})) + "\n")
    time.sleep(0.2)
wall = time.time() - t0
ru = resource.getrusage(resource.RUSAGE_CHILDREN)
cpu = ru.ru_utime + ru.ru_stime
summary = dict(summary=True, rc=p.returncode, wall=round(wall, 1), cpu=round(cpu, 1), cores=round(cpu / wall, 2), maxrss_kib=ru.ru_maxrss)
out.write(json.dumps(summary) + "\n")
print(json.dumps(summary), file=sys.stderr)
