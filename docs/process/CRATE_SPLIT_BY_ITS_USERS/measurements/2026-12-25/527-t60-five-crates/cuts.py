# 527 T60's candidate cuts, read by replay.py. A piece's paths are under the crate's main folder; `rest` holds the root and all unnamed.
NOW = {"pieces": {}, "rest": "all", "manifest": True}
SLOT = "slot alive runlock target_lock tmpfs drain left run phase nice own_writes under_load".split() + ["tests/" + t for t in
    "slot alive runlock target_lock tmpfs drain left nice own_writes under_load pool borrow room hold_mark overflow ninth critical orphan hung".split()]
LEAF = "tier_review clone_kept clone_lock".split()
OWING = "owed glyph readings prereq checkpoint snapshot coverage".split()
PASSES = "ledger_passes ledger census calibration agent_sync".split()
CLOSING = "closing gm_review".split()
CUTS = {
    "l7r_gate_rustc": {"main": "rustc", "cuts": {
        "as it stands": NOW,
        "two: the running of a cargo call (slots, locks, World) below": {"pieces": {"calls": SLOT}, "rest": "checks", "mend": {("calls", "checks")}},
    }},
    "l7r_gate_reviews": {"main": "reviews", "cuts": {
        "as it stands": NOW,
        "two: tier_review out": {"pieces": {"tier": ["tier_review"]}, "rest": "rest"},
        "two: what a delta owes out, above": {"pieces": {"owing": OWING}, "rest": "base"},
        "two: tier_review, clone_kept, clone_lock and the root below": {"pieces": {"above": OWING + PASSES + CLOSING}, "rest": "base"},
        "three: base, what a delta owes, the ledger with closing": {"pieces": {"owing": OWING, "ledger": PASSES + CLOSING}, "rest": "base"},
        "three: base with closing, what a delta owes, the ledger": {"pieces": {"owing": OWING, "ledger": PASSES}, "rest": "base"},
        "four: base, closing, what a delta owes, the ledger": {"pieces": {"owing": OWING, "ledger": PASSES, "closing": CLOSING}, "rest": "base"},
    }},
    "l7r_queue": {"main": "builder_queue", "cuts": {
        "as it stands": NOW,
        "two: memo, perf, branches, remember, light, the facts knot below": {"pieces": {"facts": "memo perf branches facts staging_start staged_waits light".split()}, "rest": "queue",
            "mend": {("facts", "queue")}},
    }},
    "l7r_gate_lane_dispatch": {"main": "m", "cuts": {
        "as it stands": NOW,
        "two: the reviews out": {"pieces": {"review": ["review"]}, "rest": "dispatch"},
        "two: the reviews and moot out, below": {"pieces": {"review": ["review", "moot"]}, "rest": "dispatch"},
        "three: the reviews, moot, dispatch": {"pieces": {"review": ["review"], "moot": ["moot"]}, "rest": "dispatch"},
    }},
    "l7r_gate_lane_batch": {"main": "m", "cuts": {
        "as it stands": NOW,
        "two: batch, halve, lock_wait, eject_ask out": {"pieces": {"apart": "batch halve lock_wait eject_ask".split()}, "rest": "run"},
        "two: fixup_carry out, above": {"pieces": {"carry": ["fixup_carry"]}, "rest": "run"},
    }},
}
