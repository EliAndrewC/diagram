#!/usr/bin/env python3
"""461 T162: a live census of every compiler process - who started it and whether it holds a build slot.

python3 t162-census.py <out.jsonl> <seconds> [every_s]

Each look (every 2 s by default) writes one JSON line: the cgroup's anonymous memory, and for each `rustc` or
`clippy-driver` process its tree and profile (read from its `--out-dir`), whether it runs under a build slot (its environment
carries `L7R_BUILD_SLOT_HELD`, which the slot's holder and the pre-warm set on the cargo they start), and its ORIGIN - the first
ancestor that names it: the pre-warm (`l7r-rust prewarm`), a guard rebuild (`l7r-guard.sh`), a gate or tool rebuild
(`l7r-gate.sh` running `cargo build --profile tool`), a checks run (`l7r-rust` other than prewarm), the landing lane or the
correctness tier (`l7r-gate lane`), or `other`. It also writes the RSS of every `l7r-gate lane` process and of any `l7r-*` process over 200 MB (the tier runner's growth).
Reads /proc only; writes nothing but its output file.
"""
import json, os, sys, time

out, secs = sys.argv[1], float(sys.argv[2])
every = float(sys.argv[3]) if len(sys.argv) > 3 else 2.0
CG = "/sys/fs/cgroup/memory.stat"


def rd(p, mode="r"):
    try:
        with open(p, mode) as f:
            return f.read()
    except OSError:
        return b"" if mode == "rb" else ""


def stat(pid):
    s = rd(f"/proc/{pid}/stat")
    if not s:
        return None, None
    comm = s[s.index("(") + 1:s.rindex(")")]
    ppid = int(s[s.rindex(")") + 2:].split()[1])
    return comm, ppid


def args(pid):
    return [a.decode("utf-8", "replace") for a in rd(f"/proc/{pid}/cmdline", "rb").split(b"\0") if a]


def rss_kb(pid):
    for l in rd(f"/proc/{pid}/status").splitlines():
        if l.startswith("VmRSS:"):
            return int(l.split()[1])
    return 0


def origin(pid):
    p, chain = pid, []
    while p > 1 and len(chain) < 40:
        comm, pp = stat(p)
        if comm is None:
            break
        a = args(p)
        line = " ".join(a)
        chain.append(comm)
        if comm == "l7r-rust" and len(a) > 1:
            return "prewarm" if a[1] == "prewarm" else "checks:" + a[1]
        if "l7r-guard.sh" in line:
            return "guard-rebuild"
        if "l7r-gate.sh" in line and "--profile tool" in rd(f"/proc/{pid}/cmdline", "rb").decode("utf-8", "replace").replace("\0", " "):
            return "tool-rebuild"
        if comm == "cargo" and "--profile" in a and "tool" in a:
            # a tool-profile build: whose wrapper started it is read further up
            up = p
            while up > 1:
                c2, up2 = stat(up)
                if c2 is None:
                    break
                l2 = " ".join(args(up))
                if "l7r-guard.sh" in l2:
                    return "guard-rebuild"
                if "l7r-gate.sh" in l2:
                    return "tool-rebuild"
                up = up2
            return "tool-rebuild:unknown-wrapper"
        if comm == "l7r-gate" and len(a) > 1 and a[1] == "lane":
            return "lane:" + ("tier" if "--tier" in a else "land")
        if comm == "l7r-gate" and len(a) > 1:
            return "gate:" + a[1]
        if comm in ("rust-analyzer",):
            return "rust-analyzer"
        p = pp
    return "other"


def tree_profile(a):
    for i, x in enumerate(a):
        if x == "--out-dir" and i + 1 < len(a):
            d = a[i + 1]
            parts = d.split("/")
            if "l7r-cargo-target" in parts:
                k = parts.index("l7r-cargo-target")
                rest = parts[k + 1:]
                return rest[0], "/".join(rest[1:-1])
            return "?", d
    return "?", "?"


end = time.time() + secs
with open(out, "a") as f:
    while time.time() < end:
        t0 = time.time()
        anon = 0
        for l in rd(CG).splitlines():
            if l.startswith("anon "):
                anon = int(l.split()[1])
        procs, lanes = [], []
        for d in os.listdir("/proc"):
            if not d.isdigit():
                continue
            pid = int(d)
            comm, _ = stat(pid)
            if comm in ("rustc", "clippy-driver"):
                a = args(pid)
                tree, prof = tree_profile(a)
                crate = a[a.index("--crate-name") + 1] if "--crate-name" in a else "?"
                held = b"L7R_BUILD_SLOT_HELD=" in rd(f"/proc/{pid}/environ", "rb")
                chain, q = [], pid
                while q > 1 and len(chain) < 12:
                    c3, q3 = stat(q)
                    if c3 is None:
                        break
                    a3 = args(q)
                    chain.append(c3 + (":" + a3[1] if c3 in ("l7r-rust", "l7r-gate") and len(a3) > 1 else ""))
                    q = q3
                procs.append({"comm": comm, "tree": tree, "prof": prof, "crate": crate, "slot": held,
                              "origin": origin(pid), "rss_kb": rss_kb(pid), "chain": chain[1:]})
            elif comm and comm.startswith("l7r-"):
                a, r = args(pid), rss_kb(pid)
                if (len(a) > 1 and a[1] == "lane") or r > 200_000:
                    lanes.append({"pid": pid, "comm": comm, "args": " ".join(a[1:])[:80], "rss_kb": r})
        f.write(json.dumps({"t": time.strftime("%Y-%m-%dT%H:%M:%SZ", time.gmtime(t0)), "anon": anon, "procs": procs, "lanes": lanes}) + "\n")
        f.flush()
        time.sleep(max(0.0, every - (time.time() - t0)))
