# 501 T94: 501 T90's candidate cuts of `l7r_guard_session` and one more, read by T90's replay.py (copied beside this file to run). A piece's paths are under the crate's main folder; `rest` holds the root and all unnamed.
NOW = {"pieces": {}, "rest": "all", "manifest": True}
SE_BUILD = "builder_confine_hooks last_run_hooks builder_stop_hooks".split()
CUTS = {
    "l7r_guard_session": {"main": "guards", "cuts": {
        "as it stands": NOW,
        "two: the builders' and the pool's guards out": {"pieces": {"pool": SE_BUILD + ["pool_idle_hooks"]}, "rest": "talk"},
        "two: the pool's idle guard out alone": {"pieces": {"pool": ["pool_idle_hooks"]}, "rest": "talk"},
        "three: builders+pool, the questions (escalation, its wake), the dispatches": {"pieces": {"pool": SE_BUILD + ["pool_idle_hooks"],
            "asks": ["escalation_hooks", "wake_calls_hooks"]}, "rest": "talk"},
        "three, the questions' two names below (lines_kept, common_of)": {"pieces": {"pool": SE_BUILD + ["pool_idle_hooks"],
            "asks": ["escalation_hooks", "wake_calls_hooks"]}, "rest": "talk", "mend": {("asks", "talk")}},
    }},
}
