# ask.py <rounds> <out.jsonl> <warm|cold>: the ask of scripts/gates/meets-staging.sh, without its limit, by turns over two replayed
# moves and two builds; each git call from GIT_TRACE2_EVENT, each ask's waits from /proc/pressure, its processor time from wait4.
import glob, hashlib, json, os, shutil, subprocess, sys, tempfile, time
from datetime import datetime
B = "/diagram/.git/l7r-tmp-kept/builders/standalone-s1924-"
TREES = {"T68": B + "replay/.worktrees/w1", "T67": B + "replay2/.worktrees/w2"}
KEPT = "/home/agent/.cache/l7r-tools/good.e3916e5024edd06b53f5557ee5c6a0b7f7a04805/"
GATES = {"kept": [KEPT + "scripts/gates/l7r-gate.sh"], "unopt": ["/tmp/standalone-s1924-gate-new"]}
def psi():
    out = {}
    for k in ("io", "cpu", "memory"):
        for l in open(f"/proc/pressure/{k}"):
            w = l.split()
            out[f"{k}_{w[0]}"] = int(w[-1].split("=")[1]) / 1e6
    return out
def drop(tree):  # the tree's clean pages and the index out of memory, no other file's
    for d, ds, fs in os.walk(tree):
        for f in fs:
            p = os.path.join(d, f)
            if os.path.islink(p): continue
            try: fd = os.open(p, os.O_RDONLY)
            except OSError: continue
            os.posix_fadvise(fd, 0, 0, os.POSIX_FADV_DONTNEED); os.close(fd)
def ask(tree, gate, cold):
    top = TREES[tree]
    common = subprocess.check_output(["git", "-C", top, "rev-parse", "--path-format=absolute", "--git-common-dir"], text=True).strip()
    if cold: drop(top)
    s = tempfile.mkdtemp(prefix="l7r-meets.", dir="/dev/shm")
    try:
        os.mkdir(s + "/objects"); os.mkdir(s + "/trace"); open(s + "/steps", "w").close()
        env = dict(os.environ, GIT_OPTIONAL_LOCKS="0", TMPDIR=s, GIT_OBJECT_DIRECTORY=s + "/objects", GIT_ALTERNATE_OBJECT_DIRECTORIES=common + "/objects",
                   L7R_MEETS_STEPS=s + "/steps", GIT_TRACE2_EVENT=s + "/trace", L7R_GATE_AS_BUILT="1", L7R_GATE_NO_BUILD="1")
        p0, t0 = psi(), time.time()
        with open(s + "/said", "wb") as o:
            p = subprocess.Popen(GATES[gate] + ["meets-staging", "refuse"], cwd=top, env=env, stdout=o, stderr=o)
            _, st, ru = os.wait4(p.pid, 0)
        t1, p1 = time.time(), psi()
        steps = [l.split(" ", 1) for l in open(s + "/steps").read().splitlines()]
        marks = [(t0, "start")] + [(float(a), b) for a, b in steps] + [(t1, "end")]
        calls = []
        for f in glob.glob(s + "/trace/*"):
            if "/" in os.path.basename(f): continue
            c = {}
            for l in open(f):
                e = json.loads(l)
                if e["event"] == "start": c.update(at=datetime.fromisoformat(e["time"].replace("Z", "+00:00")).timestamp(), argv=" ".join(e["argv"])[:110], sid=e["sid"])
                if e["event"] == "atexit" or e["event"] == "exit": c["s"] = e["t_abs"]
            if "at" in c: calls.append(dict(at=round(c["at"] - t0, 3), s=round(c.get("s", -1), 3), child="/" in c["sid"], argv=c["argv"]))
        calls.sort(key=lambda c: c["at"])
        kb = sum(os.path.getsize(os.path.join(d, f)) for d, _, fs in os.walk(s) for f in fs if "/trace" not in d) // 1024
        said = open(s + "/said", "rb").read()
        return dict(tree=tree, gate=gate, cold=cold, when=datetime.utcfromtimestamp(t0).isoformat()[:19] + "Z", rc=os.waitstatus_to_exitcode(st), total=round(t1 - t0, 3),
                    steps=[[n, round(marks[i + 1][0] - t, 3)] for i, (t, n) in enumerate(marks[:-1])], cpu=round(ru.ru_utime + ru.ru_stime, 3), majflt=ru.ru_majflt, rss_kb=ru.ru_maxrss,
                    psi={k: round(p1[k] - p0[k], 3) for k in p0}, load=os.getloadavg()[0], scratch_kb=kb, said=hashlib.sha256(said).hexdigest()[:12], said_head=said[:200].decode(errors="replace"), calls=calls)
    finally: shutil.rmtree(s, ignore_errors=True)
n, out, mode = int(sys.argv[1]), sys.argv[2], sys.argv[3]
for i in range(n):
    for t in TREES:
        for g in (("kept", "unopt") if i % 2 == 0 else ("unopt", "kept")) if mode == "warm" else ("kept",):
            r = ask(t, g, mode == "cold")
            with open(out, "a") as f: f.write(json.dumps(r) + "\n")
