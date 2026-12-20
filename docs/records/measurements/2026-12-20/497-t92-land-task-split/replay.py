#!/usr/bin/env python3
"""497 T92: a week of develop's commits replayed over candidate cuts of l7r_gate_land and l7r_gate_task.
Each commit that touched a source of either is charged every crate it compiles: the pieces it touched, every piece built on one, and
the lane crates and the binary built on one (read from which piece each names, then from their manifests). Lines are the .rs lines of
each crate as it stands, tests counted, at the branch point. A commit's edits of other crates are left out, the same in every row.
A test-only edit compiles its own piece alone (`lib only` False: no dependent is built for it).
usage: replay.py <repo> <since> <rev>"""
import collections, os, re, statistics, subprocess, sys
ROOT, SINCE, REV = sys.argv[1:4]
C = f"{ROOT}/rust/gate/crates"
LANE = ["lane_base", "lane_dispatch", "lane_watch", "lane_tier", "lane_batch", "lane_runner", "lane"]
files = {}
for c in ["land", "task", *LANE]:
    for b, _, fs in os.walk(f"{C}/{c}/src"):
        for f in fs:
            if f.endswith(".rs"):
                p = os.path.relpath(os.path.join(b, f), C)
                files[p] = open(f"{C}/{p}").read()
files.update({"bin/" + f: open(f"{ROOT}/rust/gate/src/{f}").read() for f in os.listdir(f"{ROOT}/rust/gate/src") if f.endswith(".rs")})
is_test = lambda p: bool(re.search(r"(^|/)tests(/|\.rs$)", p))
L, T = "land/src/land/", "task/src/"


def prefixes(top, names):
    return [top + n for n in names.split()]


LB = prefixes(L, "unfinished branches backup scratch_tree ended_fixup closing_report lay taken_ids")
CARRY = prefixes(L, "carry folded take_main pull_archive")
EJECT = prefixes(L, "eject_revert keep")
FILING = prefixes(L, "file_staged fast_track process_refs")
HAND = prefixes(L, "hand_in")
TOP = prefixes(L, "verbs doors route")
TB = prefixes(T, "open_tasks lacked paperwork_tree tick/text builder_done/pool_log builder_done/carried builder_tree/env builder_tree/stopped_merge builder_brief/run_held")
TICK = prefixes(T, "tick wording task_start task_unstart plan_hold phase_sources closing_split own_split set_down")
ADD = prefixes(T, "task_add task_tag task_withdraw")
LAYOUT = prefixes(T, "builder_tree/layout")
TREE = prefixes(T, "builder_tree builder_done")
BRIEF = prefixes(T, "builder_brief builder_queue pool_hold")
land5 = {"land_base": (LB, []), "land_carry": (CARRY + EJECT, ["land_base"]), "land_filing": (FILING, ["land_base", "land_carry"])}
CUTS = {
    "today": {"land": ([], ["task"]), "task": ([], [])},
    "land: carry, filing / task whole": {**land5, "land": ([], ["land_base", "land_carry", "land_filing", "task"]), "task": ([], [])},
    "land: + hand-in over the landing / task whole": {**land5, "land_run": ([], ["land_base", "land_carry", "land_filing", "task"]),
        "land_hand_in": (HAND, ["land_base", "land_carry", "land_filing", "land_run", "task"]),
        "land": (TOP, ["land_base", "land_carry", "land_filing", "land_run", "land_hand_in", "task"]), "task": ([], [])},
    "land whole / task: base, pool, tick, add": {"land": ([], ["task_base", "task_pool", "task_tick", "task_add", "task"]),
        "task_base": (TB, []), "task_pool": (TREE + BRIEF + LAYOUT, ["task_base"]), "task_tick": (TICK, ["task_base"]),
        "task_add": (ADD, ["task_base", "task_pool", "task_tick"]), "task": ([], ["task_base", "task_pool", "task_tick", "task_add"])},
}
task6 = {"task_base": (TB, []), "task_tree": (TREE + LAYOUT, ["task_base"]), "task_brief": (BRIEF, ["task_base", "task_tree"]),
         "task_tick": (TICK, ["task_base"]), "task_add": (ADD, ["task_base", "task_tree", "task_brief", "task_tick"]),
         "task": ([], ["task_base", "task_tree", "task_brief", "task_tick", "task_add"])}
alltask = ["task_base", "task_tree", "task_brief", "task_tick", "task_add", "task"]
CUTS["land whole / task: base, tree, brief, tick, add"] = {"land": ([], alltask), **task6}
full = {**land5, "land_run": ([], ["land_base", "land_carry", "land_filing", "task_base", "task_tree", "task_tick"]),
        "land_hand_in": (HAND, ["land_base", "land_carry", "land_filing", "land_run", "task_base", "task_tree", "task_brief", "task_tick", "task_add"]),
        "land": (TOP, ["land_base", "land_carry", "land_filing", "land_run", "land_hand_in", "task_base", "task_tick"])}
full["land_carry"] = (CARRY + EJECT, ["land_base", "task_base"])
full["land_filing"] = (FILING, ["land_base", "land_carry", "task_base", "task_tick"])
CUTS["both, every piece"] = {**full, **task6}
CUTS["both, hand-in kept in land"] = {**{k: v for k, v in full.items() if k not in ("land_run", "land_hand_in", "land")},
    "land": ([], ["land_base", "land_carry", "land_filing", *alltask[:5]]), **task6}
ITEMS = {"task/src/builder_done.rs": {"REFS": "task_base", "held_by": "task_base", "held_and_subjects": "task_base"}}
# what a path names first decides its piece: the small items each cut moves down, by their first two segments
DOWN = {"task": {("builder_done", "held_by"), ("builder_done", "held_and_subjects"), ("builder_done", "REFS"), ("tick", "spec_dir"), ("tick", "repo_root"),
                 ("builder_done", "carried"), ("builder_tree", "stopped_merge"), ("builder_brief", "run_held"), ("builder_tree", "lock")}}


def piece(cut, p):
    if p.startswith(("land/", "task/")):
        best = ("", "land" if p.startswith("land/") else "task")
        if p.startswith("land/") and "land_run" in cut:
            best = ("", "land_run")
        for k, (ps, _) in cut.items():
            for x in ps:
                if (p == x + ".rs" or p.startswith(x + "/")) and len(x) > len(best[0]):
                    best = (x, k)
        return best[1]
    return p.split("/")[0]


def named(cut, text):
    got = set()
    for crate, mods in re.findall(r"l7r_gate_(land|task)::((?:\w+(?:::)?)+)", re.sub(r"(?m)(^|\s)//.*$", r"\1", text)):
        q = [x for x in mods.split("::") if x]
        q = q[1:] if crate == "land" and q[:1] == ["land"] else q
        if crate == "task" and tuple(q[:2]) in DOWN["task"] and "task_base" in cut:
            got.add("task_base")
            continue
        top = L if crate == "land" else T
        head = {"pick_copy": "carry", "tasks_md": "carry", "tasks_union": "carry", "hand_in_crates_of": "hand_in", "hand_in_completed": "hand_in", "hand_in_lane_pass": "hand_in",
                "hand_in_with": "verbs", "cli_held": "verbs", "HandHold": "route", "HAND_HOLD": "route", "cli": "verbs"}.get(q[0] if q else "", "/".join(q[:2]))
        got.add(piece(cut, top + head + ".rs") if (top + head + ".rs") in files else piece(cut, top + (q[0] if q else "x") + ".rs"))
    return got


commits = []
out = subprocess.run(["git", "-C", ROOT, "log", "--no-merges", "--since", SINCE, "--format=@%h", "--name-only", REV, "--",
                      "rust/gate/crates/land/src", "rust/gate/crates/task/src"], capture_output=True, text=True, check=True).stdout
for b in out.split("@")[1:]:
    ps = [p[len("rust/gate/crates/"):] for p in b.split("\n")[1:] if p.endswith(".rs")]
    if ps:
        commits.append(ps)
print(f"{len(commits)} commits since {SINCE} at {REV}")
for name, cut in CUTS.items():
    size = collections.Counter()
    deps = {k: set(d) for k, (_, d) in cut.items()}
    for p, s in files.items():
        size[piece(cut, p)] += s.count("\n")
    for c in [*LANE, "bin"]:
        deps[c] = set()
        for p, s in files.items():
            if p.split("/")[0] == c and not is_test(p):
                deps[c] |= named(cut, s)
        if c == "bin":
            deps[c] |= {"lane", "lane_dispatch", "lane_runner"}
        else:
            m = open(f"{C}/{c}/Cargo.toml").read().split("[dev-dependencies]")[0]
            deps[c] |= {x for x in LANE if re.search(rf"(?m)^l7r_gate_{x} ", m)}
    ours = set(cut)

    def above(s):
        got = set(s)
        while True:
            more = {c for c, d in deps.items() if d & got} - got
            if not more:
                return got
            got |= more

    own, every, big, loop = [], [], [], []
    for ps in commits:
        lib = {piece(cut, p) for p in ps if not is_test(p)}
        hit = {piece(cut, p) for p in ps}
        built = above(lib) | hit
        own.append(sum(size[c] for c in built & ours))
        every.append(sum(size[c] for c in built))
        loop.append(sum(size[c] for c in hit))
        big.append(max(size[c] for c in hit))
    print(f"\n== {name}\n   " + ", ".join(f"{k} {size[k] / 1000:.1f}k" for k in cut))
    m = statistics.mean
    print(f"   mean lines a commit: its own pieces {m(loop) / 1000:.1f}k (largest {m(big) / 1000:.1f}k); land and task, with what is built on them {m(own) / 1000:.1f}k;"
          f" with the lane crates and the binary {m(every) / 1000:.1f}k (median {statistics.median(every) / 1000:.1f}k)")
