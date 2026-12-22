# 501 T90's candidate cuts, read by replay.py. A piece's paths are under the crate's main folder; `rest` holds the root and all unnamed.
NOW = {"pieces": {}, "rest": "all", "manifest": True}
RC_SLOT = "slot alive runlock target_lock tmpfs drain left run phase nice own_writes under_load".split() + ["tests/" + t for t in
    "slot alive runlock target_lock tmpfs drain left nice own_writes under_load pool borrow room hold_mark overflow ninth critical orphan hung".split()]
RC_PRE = ["prewarm"] + ["tests/" + t for t in "prewarm prewarm_stranded prewarm_late_red prewarm_cover_run prewarm_tool prewarm_cover_base prewarm_jobs prewarm_yield prewarm_pool prewarm_slow critical_wait critical_repair".split()]
RC_TEXT = "manifests fn_length comments".split() + ["tests/" + t for t in "fn_length fn_split comments".split()]
LEAF = {"BUILD_CRITICAL": "reads", "unit_tests_only": "reads", "declared": "reads"}
RV_OWED = "owed glyph readings prereq checkpoint snapshot".split()
RV_LEDGER = "ledger_passes ledger census calibration gm_review closing clone_lock agent_sync coverage".split()
PL_VERBS = "procedure/close procedure/apply procedure/take".split()
PL_KNOT = "sections template checklist folded once history inside lint show status task procedure merge split".split()
PL_ITEMS = {**{k: "knot" for k in "HAND_IN_MARK procedure_gate_in decision decision_in unreviewed touched_features procedure_owed replaces_plan_review resolve_feature active_feature red_exit_unrouted box_suffix builds built_inside built_inside_box carried Host unwritten Shared Merge merge_carried merge_files Carried archive_finished git_line pretty".split()},
            "new_ground_run": "verbs", "scope_at_hand_in": "verbs", "tier_review_owed": "door", "rounds_of": "door", "feature_task": "door", "task_ids": "door", "Accepted": "door"}
SE_BUILD = "builder_confine_hooks last_run_hooks builder_stop_hooks".split()
CUTS = {
    "l7r_guard_session": {"main": "guards", "cuts": {
        "as it stands": NOW,
        "two: the builders' and the pool's guards out": {"pieces": {"pool": SE_BUILD + ["pool_idle_hooks"]}, "rest": "talk"},
        "two: the pool's idle guard out alone": {"pieces": {"pool": ["pool_idle_hooks"]}, "rest": "talk"},
        "three: builders+pool, the questions (escalation, its wake), the dispatches": {"pieces": {"pool": SE_BUILD + ["pool_idle_hooks"],
            "asks": ["escalation_hooks", "wake_calls_hooks"]}, "rest": "talk"},
    }},
    "l7r_gate_rustc": {"main": "rustc", "root_down": set(), "cuts": {
        "as it stands": NOW,
        "no split: the three names the lane reads moved below": {"pieces": {"reads": ["manifests"]}, "rest": "all", "items": LEAF, "mend": {("reads", "all")}},
        "two: that, and the running of a cargo call (slots, locks, World) below": {"pieces": {"reads": ["manifests"], "calls": RC_SLOT}, "rest": "checks",
            "items": LEAF, "mend": {("reads", "checks"), ("calls", "checks")}},
        "three: that, and the pre-warm above": {"pieces": {"reads": ["manifests"], "calls": RC_SLOT, "prewarm": RC_PRE}, "rest": "checks",
            "items": LEAF, "mend": {("reads", "checks"), ("calls", "checks"), ("calls", "prewarm"), ("checks", "prewarm")}, "add": [("l7r_gate_program_rest", "prewarm")]},
    }},
    "l7r_gate_reviews": {"main": "reviews", "cuts": {
        "as it stands": NOW,
        "wait_reply out alone": {"pieces": {"wait": ["wait_reply"]}, "rest": "rest", "mend": {("rest", "wait")}},
        "three: wait_reply, tier_review, the rest": {"pieces": {"wait": ["wait_reply"], "tier": ["tier_review"]}, "rest": "rest", "mend": {("rest", "wait"), ("rest", "tier")}},
        "four: wait_reply, tier_review, what a delta owes, the ledger and closing": {"pieces": {"wait": ["wait_reply"], "tier": ["tier_review"],
            "owing": RV_OWED, "ledger": RV_LEDGER}, "rest": "base"},
    }},
    "l7r_gate_plan": {"main": "plan", "cuts": {
        "as it stands": NOW,
        "two: the procedures' verbs above": {"pieces": {"verbs": PL_VERBS}, "rest": "knot", "items": {k: ("knot" if v == "door" else v) for k, v in PL_ITEMS.items()}, "mend": {("knot", "verbs")}},
        "three: the knot below, the bundle/record/approach door and the verbs above": {"pieces": {"verbs": PL_VERBS, "knot": PL_KNOT}, "rest": "door", "items": PL_ITEMS,
            "mend": {("knot", "door"), ("knot", "verbs"), ("verbs", "door")}},
    }},
}
