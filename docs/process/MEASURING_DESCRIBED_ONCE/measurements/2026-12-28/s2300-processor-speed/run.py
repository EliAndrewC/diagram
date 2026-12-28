# One fixed command, over and over on one core of each kind, each run a JSON line: its processor seconds, the core's mean speed while it
# ran, and the mean speed of all the cores, as the sampler takes it, read ten times a second meanwhile. The commands: the two loops of
# fixed_work.c, and gcc at -O2 on 600 functions made here, a compile standing for the work our steps do.
#   run.py <the built fixed_work> <the lines' file> <seconds to go on for>
import glob, json, os, subprocess, sys, time

FREQ = glob.glob("/sys/devices/system/cpu/cpu*/cpufreq/scaling_cur_freq")
CORES = {"performance": "10", "efficiency": "12", "low-power": "20"}
WORK, LINES, SECONDS = sys.argv[1], sys.argv[2], float(sys.argv[3])
SOURCE = LINES + ".c"


def ghz(files):
    return sum(int(open(f).read()) for f in files) / len(files) / 1e6


with open(SOURCE, "w") as f:
    for i in range(600):
        f.write(f"int f{i}(int *a, int n) {{ int s = {i}; for (int i = 0; i < n; i++) {{ if (a[i] % {i + 2}) s += a[i] * {i + 3};"
                f" else s ^= a[(i * {i + 5}) % n]; }} return s; }}\n")

end = time.time() + SECONDS
while time.time() < end:
    for core, cpu in CORES.items():
        own = f"/sys/devices/system/cpu/cpu{cpu}/cpufreq/scaling_cur_freq"
        for kind in ("compute", "memory", "compile"):
            gcc = ["taskset", "-c", cpu, "gcc", "-O2", "-S", "-o", "/dev/null", SOURCE]
            argv = gcc if kind == "compile" else [WORK, cpu, kind]
            started, machine, here, before = time.time(), [], [], os.times()
            p = subprocess.Popen(argv, stdout=subprocess.PIPE, stderr=subprocess.DEVNULL, text=True)
            while p.poll() is None:
                machine.append(ghz(FREQ))
                here.append(ghz([own]))
                time.sleep(0.1)
            wall, after = time.time() - started, os.times()
            if kind == "compile":
                cpu_s = after.children_user + after.children_system - before.children_user - before.children_system
                core_ghz = sum(here) / len(here)
            else:
                cpu_s, core_ghz, wall = map(float, p.stdout.read().split())
            row = {"at": round(started), "core": core, "kind": kind, "cpu_s": round(cpu_s, 4), "core_ghz": round(core_ghz, 4),
                   "wall_s": round(wall, 2), "machine_ghz": round(sum(machine) / len(machine), 4),
                   "load1": float(open("/proc/loadavg").read().split()[0])}
            with open(LINES, "a") as f:
                f.write(json.dumps(row) + "\n")
