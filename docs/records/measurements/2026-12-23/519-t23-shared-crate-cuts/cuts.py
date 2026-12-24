# 519 T23's candidate cuts, read by replay.py: a piece's paths are under its crate's src/; what is not named stays in the crate.
EACH = lambda c: {m: [m] for m in each_of(cr, c)}
LANE_LEAVES = "coordinator behind wait_for owed_due deliberate handover respawn map_work".split()
WAKE = "lane_wake lane_hold deliberate".split()
BASE_LEAVES = "guard_files mem_limit pids memuse suite_tools difflib once held".split()
KNOB_COMMITS = "31a5fcf49c 73bf44aee1 4cbe4fdeba df0654dd83 4029f212d6 376e0cd428 71eedd801a 2eec0663c0 b005dd17f0 48bfebb28c".split()
KNOBS = lambda to: ("l7r_lane", "tiers.rs", KNOB_COMMITS, to)
KNOB_ITEMS = {"l7r_lane": {"tiers/" + x: "l_knobs" for x in "KNOBS describe set knob By Change env_refusal Takes".split()}}
# names of the queue that crates above it read and that stand, or would stand, below it: the repairs' words are the lane's own, re-exported
WORDS = {"builder_queue/repairs/" + x: "l7r_lane" for x in "FILE FIXUP INTEGRATE REFUSED Repair staged/WHY_ON_TOP staged/MAIN_KEY".split()}
CLASS = {**{"builder_queue/" + x: "l7r_lane" for x in "BUILDERS recorded".split()},
         **{"builder_queue/policy/" + x: "l7r_lane" for x in "bugfix blocking detection measurement BUGFIX_TAG BLOCKING_TAG DETECTION_TAG".split()}}
LINE = {"builder_queue/" + x: "l7r_lane" for x in "parse Entry".split()}
BRIEF = ["builder_brief", "context", "task_refs"]
REST = [x for x in "behind builder_auto clone_refused coordinator deliberate fix_task handover lane_hold lane_log lane_wake map_work owed_due pool_hold repair_type respawn switches tiers validation wait_for".split()]
PATHS = ["coordinator", "behind"]
CUTS = {
    "bound: base, every module a crate": {"cut": {"l7r_base": EACH("l7r_base")}},
    "bound: lane, every module a crate": {"cut": {"l7r_lane": EACH("l7r_lane")}},
    "bound: queue, every module a crate": {"cut": {"l7r_queue": EACH("l7r_queue")}},
    "bound: all three": {"cut": {c: EACH(c) for c in SHARED}},
    "base: its rarely named leaves out": {"cut": {"l7r_base": {"b_leaves": BASE_LEAVES}}},
    "base: guard_files alone out": {"cut": {"l7r_base": {"b_guard_files": ["guard_files"]}}},
    "base: the pool's registry and the running of tools out": {"cut": {"l7r_base": {"b_pool": ["builder_pool"], "b_tool": ["tool", "untracked"]}}},
    "lane: the leaves out": {"cut": {"l7r_lane": {"l_leaves": LANE_LEAVES}}},
    "lane: coordinator and behind out": {"cut": {"l7r_lane": {"l_coord": ["coordinator", "behind"]}}},
    "lane: the wake out": {"cut": {"l7r_lane": {"l_wake": WAKE}}},
    "lane: the leaves and the wake out": {"cut": {"l7r_lane": {"l_wake": WAKE, "l_leaves": [x for x in LANE_LEAVES if x != "deliberate"]}}},
    "lane: the log and wake above tiers, brief, refs": {"cut": {"l7r_lane": {"l_log": WAKE + ["lane_log", "wait_for", "owed_due"]}}},
    "lane: what the event log names below the rest": {"cut": {"l7r_lane": {"l_rest": REST}}},
    "lane: the knobs' list a settings file": {"cut": {}, "data": [KNOBS(None)]},
    "lane: the knobs' list in a crate above": {"cut": {"l7r_lane": {"l_knobs": []}}, "items": KNOB_ITEMS, "data": [KNOBS("l_knobs")]},
    "queue: the repairs' words read from the lane": {"cut": {"l7r_queue": {}}, "items": {"l7r_queue": WORDS}},
    "queue: those, and a task's class and the builder count moved below": {"cut": {"l7r_queue": {}}, "items": {"l7r_queue": {**WORDS, **CLASS}}},
    "queue: those, and the queue line's reading moved below": {"cut": {"l7r_queue": {}}, "items": {"l7r_queue": {**WORDS, **CLASS, **LINE}}},
    "paths: coordinator, behind and base's guard_files in one crate": {"cut": {"l7r_lane": {"paths": PATHS}, "l7r_base": {"paths": ["guard_files"]}}},
    "both: the queue's three and the knobs a settings file": {"cut": {"l7r_queue": {}}, "items": {"l7r_queue": {**WORDS, **CLASS, **LINE}}, "data": [KNOBS(None)]},
    "all: those, and the paths crate": {"cut": {"l7r_queue": {}, "l7r_lane": {"paths": PATHS}, "l7r_base": {"paths": ["guard_files"]}}, "items": {"l7r_queue": {**WORDS, **CLASS, **LINE}}, "data": [KNOBS(None)]},
    "all, and the wake out": {"cut": {"l7r_queue": {}, "l7r_lane": {"paths": PATHS, "l_wake": WAKE}, "l7r_base": {"paths": ["guard_files"]}}, "items": {"l7r_queue": {**WORDS, **CLASS, **LINE}}, "data": [KNOBS(None)]},
    "all, and what the event log names below": {"cut": {"l7r_queue": {}, "l7r_lane": {"paths": PATHS, "l_rest": [x for x in REST if x not in PATHS]}, "l7r_base": {"paths": ["guard_files"]}}, "items": {"l7r_queue": {**WORDS, **CLASS, **LINE}}, "data": [KNOBS(None)]},
}
