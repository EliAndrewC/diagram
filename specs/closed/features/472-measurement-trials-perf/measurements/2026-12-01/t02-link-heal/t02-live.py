#!/usr/bin/env python3
"""472 T02 (451 T362): the gate test build's link heal (rust/gate/crates/rustc/src/rustc/stale.rs, 451 T336) run once on a
really broken cache, in the pool tree diagram-backlog-b2, plus the narrower drop T336 did not measure.

usage: t02-live.py OUT.jsonl
  1. break: T336's harness (dev/measurements/2026-11-26/prewarm-link/t336-harness.py, its tree moved to this one) dirties the
     guard's sources by comment probes, cuts two test builds at 4-10 s, then a full build, until the full build fails its link
     (`undefined hidden symbol`), at most 12 rounds;
  2. narrow: drop ONLY the incremental directories holding a unit the linker named (`<unit>.o` in a session) and the named
     build's fingerprint, build again by hand: does it link?
  3. break again as in 1;
  4. the real `make rust-test CRATE=rust/guard FRESH=1` (FRESH: comment probes do not move the test key, 449 T112): healed only on
     the 'mixed incremental session' line of stale.rs, its 'dropped ... linked' tail, or a `link-heal` Phase line.
"""
import importlib.util, json, os, random, re, shutil, subprocess, sys, time

WORK = os.path.dirname(os.path.abspath(__file__))
ROOT = "/diagram/.clones/diagram-backlog-b2"
spec = importlib.util.spec_from_file_location("h", ROOT + "/dev/measurements/2026-11-26/prewarm-link/t336-harness.py")
h = importlib.util.module_from_spec(spec)
spec.loader.exec_module(h)
# the harness's tree, moved to this one (its paths are module globals read at call time)
h.ROOT = ROOT
h.TGT = os.path.expanduser("~/.cache/l7r-cargo-target/diagram-backlog-b2")
h.INC = h.TGT + "/debug/incremental"
h.DEPS = h.TGT + "/debug/deps"
h.FILES = [f.replace("/diagram/.clones/diagram-backlog-t270", ROOT) for f in h.FILES]
h.WORDS = [w.replace("/diagram/.clones/diagram-backlog-t270", ROOT) for w in h.WORDS]
h.WORK = WORK
ENV = dict(os.environ, SPECIFY_FEATURE="472-measurement-trials-perf",
           SPECIFY_FEATURE_DIRECTORY="specs/472-measurement-trials-perf")
UNIT = re.compile(r"/deps/(l7r_guard)-([0-9a-f]+)\.([0-9a-z]+)\.rcgu\.o")


def brk(rng, label):
    for i in range(12):
        h.dirty(f"t02-{label}-{i}-{int(time.time())}", i % 2 == 1)
        cuts = []
        for _ in range(2):
            at = round(rng.uniform(4, 10), 2)
            b = h.build(cut_at=at, log=f"{WORK}/t02-cut.err")
            cuts.append((at, b.get("cut"), b["secs"]))
        probe = h.build(log=f"{WORK}/t02-probe-{label}.err")
        print(label, "probe", i, probe["code"], probe["link_fail"], cuts, flush=True)
        if probe["link_fail"]:
            return {"rounds": i + 1, "link_fail": probe["link_fail"], "probe_secs": probe["secs"], "cuts": cuts}
    return None


def narrow(err):
    text = open(err, errors="replace").read()
    units = {(m.group(2), m.group(3)) for m in UNIT.finditer(text)}
    hashes = {u[0] for u in units}
    names = {u[1] for u in units}
    dirs = set()
    for d in os.listdir(h.INC):
        if not d.startswith("l7r_guard-"):
            continue
        for s in os.listdir(f"{h.INC}/{d}"):
            p = f"{h.INC}/{d}/{s}"
            if os.path.isdir(p) and any(f"{n}.o" in os.listdir(p) for n in names):
                dirs.add(d)
    prints = [f for f in os.listdir(h.TGT + "/debug/.fingerprint") if any(f.endswith("-" + x) for x in hashes)]
    all_dirs = [d for d in os.listdir(h.INC) if d.startswith("l7r_guard-")]
    for d in dirs:
        shutil.rmtree(f"{h.INC}/{d}")
    for f in prints:
        shutil.rmtree(f"{h.TGT}/debug/.fingerprint/{f}")
    b = h.build(log=f"{WORK}/t02-narrow.err")
    return {"units_named": len(names), "guard_inc_dirs": len(all_dirs), "dropped_dirs": sorted(dirs), "dropped_prints": prints,
            "code": b["code"], "link_fail": b["link_fail"], "secs": b["secs"], "other_err": b["other_err"]}


def real():
    log = f"{WORK}/t02-real-run.log"
    t0 = time.time()
    with open(log, "wb") as out:
        code = subprocess.run(["make", "rust-test", "CRATE=rust/guard", "FRESH=1",
                               "REASON=472 T02 measures the link heal on a broken cache"],
                              cwd=ROOT, env=ENV, stdin=subprocess.DEVNULL, stdout=out, stderr=subprocess.STDOUT).returncode
    text = open(log, errors="replace").read()
    return {"code": code, "secs": round(time.time() - t0, 2), "link_fail": text.count("undefined hidden symbol"),
            "healed_line": [l[:600] for l in text.split("\n") if "mixed incremental session" in l][:2],
            "linked_tail": "built again: linked" in text, "test_result": [l for l in text.split("\n") if "test result" in l][:3]}


def main(out):
    rng = random.Random(472)
    rec = {"task": "472 T02", "load_start": os.getloadavg()[0]}
    h.clean()
    base = h.build(log=f"{WORK}/t02-base.err")
    rec["base"] = {"code": base["code"], "secs": base["secs"]}
    print("base", base["code"], base["secs"], flush=True)
    try:
        rec["break1"] = brk(rng, "b1")
        if rec["break1"]:
            rec["narrow"] = narrow(f"{WORK}/t02-probe-b1.err")
            print("narrow", json.dumps(rec["narrow"]), flush=True)
        rec["break2"] = brk(rng, "b2")
        if rec["break2"]:
            before = h.session_dirs()
            rec["real"] = real()
            rec["real"]["guard_dirs_before"] = sorted({d.split("/")[0] for d in before})
            rec["real"]["guard_dirs_after"] = sorted({d.split("/")[0] for d in h.session_dirs()})
            print("real", json.dumps(rec["real"])[:2000], flush=True)
    finally:
        h.clean()
        rec["load_end"] = os.getloadavg()[0]
        with open(out, "a") as f:
            f.write(json.dumps(rec) + "\n")


if __name__ == "__main__":
    main(sys.argv[1])
