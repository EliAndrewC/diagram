#!/usr/bin/env python3
"""494 T16: candidate splits of l7r_shared and l7r_guard judged on the module graph (graph.py's graph.json) and the workspace's
library dependencies (deps.json).
For a split: each piece's lines, its library edges to the other pieces, whether the pieces are acyclic, the edges that point the
wrong way (each with its evidence), and the last two weeks' commits replayed: a commit to a library file rebuilds its piece and
every crate that depends on that piece, through any path, so the mean crates rebuilt a commit is compared with today's.
MOVES names the items whose move to a lower module the split assumes: a path opening with the key counts as the value's module.
usage: split.py <dir holding graph.json and deps.json> [moved]
`moved` (494 T39) judges a tree whose items have moved: MOVES and REPAIR emptied, and the three modules T39's moves place in the lane
named there - `repair_type` and `task_refs` (made by it) and `wait_for`, which names the lane and no longer the queue."""
import collections, json, os, sys
D = sys.argv[1]
G = json.load(open(os.path.join(D, "graph.json"))); DEPS = json.load(open(os.path.join(D, "deps.json")))
MAP = {"l7r_mode_a", "l7r_phases"}  # left out of the checks while map-work is off

MOVES = {  # small items (constants, helpers) that move down; the module each would join
    "builder_queue::count": "env", "builder_queue::is_task": "py_text", "builder_queue::LOG": "names", "builder_queue::FILE": "names",
    "lane_wake::FILE": "names", "lane_wake::DIR": "names", "lane_wake::dir": "names", "builder_queue::DONE_REFS": "names",
    "checks::reply::py_lines": "py_text", "checks::falsy": "pyjson", "checks::now": "iso", "checks::arbiter::epoch": "iso",
    "checks::arbiter::py_text": "pyjson", "lane_log::kept": "kept_file", "ledger::folder": "ledger",
    "builder_queue::policy::MEASUREMENT_TAG": "names", "builder_queue::policy::on_main::STAGING": "names",
    "builder_queue::task_refs": "task_refs", "pool_hold::soft_cap": "soft_cap",
    "guards::event_log_hooks::common_git_dir": "layout", "guards::event_log_hooks::log_path": "layout",
    "handover::utc": "iso",
}
BASE = """regex py_text pyjson sha1 sha256 iso env signal poll spawn tempdir html_text url_host cited_url blocked difflib shape spelled
 escape plan_text make state once listed held change_kind guard_files wait memuse pids settings suite_tools::pylex suite_tools guards
 names kept_file task_refs soft_cap log session transcript layout builder_pool usage tool (root)""".split()
RECORDS = "tree speckit ledger checks procedure parked attempts consulted records".split()
PROTO = "protocol guards::house_style_hooks guards::conflict_marker_hooks guards::feature_approval_hooks".split()
LANE = "tiers switches validation map_work lane_log lane_wake lane_hold pool_hold builder_auto builder_brief context base_refused clone_refused deliberate owed_due coordinator handover".split()
QUEUE = "builder_queue handout sched_pass guards::set_down_hooks guards::event_log_hooks wait_for".split()

if "moved" in sys.argv[2:]:
    MOVES = {}; QUEUE.remove("wait_for"); BASE.remove("task_refs"); LANE += ["wait_for", "task_refs", "repair_type"]

def piece_map(**kw): return {m: p for p, ms in kw.items() for m in ms}
SPLITS = {
    "today (one crate)": None,
    "two: base / rest": piece_map(base=BASE, rest=RECORDS + PROTO + LANE + QUEUE),
    "four: base / records / hooks / pool": piece_map(base=BASE, records=RECORDS, hooks=PROTO, pool=LANE + QUEUE),
    "five: base / records / hooks / lane / queue": piece_map(base=BASE, records=RECORDS, hooks=PROTO, lane=LANE, queue=QUEUE),
    "five, the Repair type moved to lane": piece_map(base=BASE, records=RECORDS, hooks=PROTO, lane=sorted({*LANE, "repair_type"}), queue=QUEUE),
}
REPAIR = [("builder_queue::repairs::Repair", "repair_type"), ("builder_queue::repairs::FILE", "repair_type")]
if "moved" in sys.argv[2:]: REPAIR = []

def unit(path, extra=()):
    for k, v in sorted([*MOVES.items(), *extra], key=lambda x: -len(x[0])):
        if path == k or path.startswith(k + "::"): return v
    p = path.split("::")
    if p[0] in ("guards", "suite_tools"): return "::".join(p[:2])
    return p[0]

def closure(rev, start):
    seen, todo = set(), [start]
    while todo:
        for y in rev.get(todo.pop(), ()):
            if y not in seen: seen.add(y); todo.append(y)
    return seen

def cyc(g):  # nodes on a cycle
    return sorted(n for n in g if n in closure(g, n))

S = G["l7r_shared"]; M = S["modules"]
for name, pm in SPLITS.items():
    print("\n##", name)
    extra = REPAIR if "Repair" in name else ()
    of = (lambda m: "shared") if pm is None else (lambda m: pm.get(m, "?" + m))
    lib, tst = collections.Counter(), collections.Counter()
    for m, x in M.items(): lib[of(m)] += x["lib"]; tst[of(m)] += x["test"]
    g = collections.defaultdict(set); why = collections.defaultdict(list)
    for k, ev in G["evidence"].items():
        if not k.startswith("l7r_shared "): continue
        src = k[len("l7r_shared "):].split(" -> ")[0]
        for e in ev:
            f, p = e.split(" ", 1); a, b = of(src), of(unit(p, extra))
            if a != b: g[a].add(b); why[(a, b)].append(src + ": " + e)
    for p in lib: g.setdefault(p, set())
    order = cyc(dict(g))
    up = collections.Counter()
    for k, ev in G["test_evidence"].items():
        if k.startswith("l7r_shared "):
            src = k[len("l7r_shared "):].split(" -> ")[0]
            for e in ev:
                a, b = of(src), of(unit(e.split(" ", 1)[1], extra))
                if a != b and b not in g[a]: up[(a, b, e.split(" ", 1)[0])] += 1
    files = collections.Counter((a, b) for a, b, _ in up)
    print("tests naming a piece theirs does not build on (files):", {f"{a}->{b}": n for (a, b), n in files.items()} or "none")
    print("cycle among pieces:", order or "none")
    for a in order:
        for b in g[a]:
            if b in order and len(why[(a, b)]) < 9: print("   ", a, "->", b, why[(a, b)])
            elif b in order: print("   ", a, "->", b, len(why[(a, b)]), "uses")
    deps = {c: {d for d in ds if d != "l7r_shared"} for c, ds in DEPS.items() if c not in MAP and c != "l7r_shared"}
    short = {c: ("guard" if c == "l7r_guard" else c.replace("l7r_gate_", "").replace("l7r_", "")) for c in deps}
    direct = collections.defaultdict(set)
    for c in deps:
        for path, (l, t) in G["dep_paths"].get(short[c], {}).items():
            if l and path not in ("self", ""): deps[c].add(of(unit(path, extra))); direct[of(unit(path, extra))].add(short[c])
    for p in lib: deps[p] = set(g[p])
    rev = collections.defaultdict(set)
    for c, ds in deps.items():
        for d in ds: rev[d].add(c)
    for p in sorted(lib, key=lambda x: len(g[x])):
        print(f"{p}: {lib[p]}+{tst[p]} lines, harness {0.213 + 0.0109 * (lib[p] + tst[p]) / 1000:.2f} GB by the opt-0 fit; on {sorted(g[p])}; direct dependents {len(direct[p])}; rebuilt with it {len(closure(rev, p) - {p})}")
    tot = n = 0; hist = collections.Counter(); hit = collections.Counter()
    for h, ms in S["commit_list"]:
        if not ms: continue
        ps = {of(m) for m in ms}; r = set(ps)
        for p in ps: r |= closure(rev, p)
        tot += len(r); n += 1; hist["+".join(sorted(ps))] += 1
        for p in ps: hit[p] += 1
    print(f"{n} commits to its library files: mean {tot / n:.1f} crates compiled a commit; commits touching each piece {dict(hit)}")

print("\n## l7r_guard by family")
R = G["l7r_guard"]["modules"]
FAM = {
    "run_state": "finished_run_hooks stall_watchdog_hooks scratch_sweep_hooks idle_tests_hooks agent_stall_hooks measure_hooks builder_pool_hooks gate_write_hooks no_poll_hooks make_only_hooks guard_file_hooks phase_source_hooks clone_sync_hooks static_runs_hooks gate_hooks shell_check_hooks context_cap_hooks new_file_hooks blocked_fetch_hooks engine_freeze_hooks pair_hooks readme_hooks",
    "session": "pool_idle_hooks coordinator_hooks escalation_hooks review_round_hooks builder_brief_hooks builder_stop_hooks builder_confine_hooks workflow_hooks agent_model_hooks agent_prefix_hooks wake_calls_hooks",
}
fam = {"guards::" + m: k for k, v in FAM.items() for m in v.split()}
def fof(m): return "tools" if m.startswith("suite_tools") or m in ("(root)", "stop_budget", "guards::case_tables") else "support" if m == "guards" else fam.get(m, "tree_rules")
ed = collections.defaultdict(list); lib = collections.Counter(); tst = collections.Counter()
for m, x in R.items(): lib[fof(m)] += x["lib"]; tst[fof(m)] += x["test"]
for k, ev in G["evidence"].items():
    if k.startswith("l7r_guard "):
        a, b = k[len("l7r_guard "):].split(" -> ")
        if fof(a) != fof(b): ed[(fof(a), fof(b))] += [a + ": " + e for e in ev]
for p in lib: print(f"{p}: {lib[p]}+{tst[p]} lines, harness {0.217 + 0.0118 * (lib[p] + tst[p]) / 1000:.2f} GB by the opt-2 fit")
g = collections.defaultdict(set)
for (a, b), ev in ed.items(): g[a].add(b); print(a, "->", b, len(ev), ev[:6])
print("cycle:", cyc(dict(g)) or "none")
hit = collections.Counter(); n = 0
for h, ms in G["l7r_guard"]["commit_list"]:
    if ms: n += 1; hit["+".join(sorted({fof(m) for m in ms}))] += 1
print(n, "commits", hit.most_common())
