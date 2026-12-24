# 519 T36's cut, read by 519 T23's replay.py: what event_log, tree_rules, session, command_rules, tree and semantic name of l7r_lane.
T36_WHOLE = ["builder_brief", "context", "switches", "lane_wake/launched", "lane_wake/session_proc"]
T36_READ = "HAND_IN_BASE REVIEW_TIER BUILDER_REUSE EMBED_PLACES COORDINATOR_FOREGROUND_S FOREGROUND_S foreground_s embed_places_at clone_of value hand_in_base ReviewTier review_tier common_of review_tier_at Reuse builder_reuse builder_reuse_at knob Knob Knobs Takes knobs".split()
T36_ITEMS = {"l7r_lane": {**{"tiers/" + x: "facts" for x in T36_READ},
    **{"lane_wake/agent/" + x: "facts" for x in "ENV CHILD_ENV PROC_ENV started_by started headless_by headless_here lives testkit".split()},
    **{"lane_wake/" + x: "facts" for x in "RUNNER_LOCK runner_lives lock_held".split()},
    "lane_log/OPEN_FIELD": "facts", "wait_for/parse": "facts", "wait_for/Cond": "facts", "wait_for/FORMS": "facts",
    "task_refs/TASK_BRANCHES": "facts", "task_refs/names": "facts"}}
T36_SPLIT = ["tiers.rs", "tiers/knobs.rs", "lane_wake/agent.rs", "task_refs.rs", "wait_for.rs"]
CUTS = {
    "facts, a split file's edits left to the lane": {"cut": {"l7r_lane": {"facts": T36_WHOLE}}, "items": T36_ITEMS},
    "facts, a split file's edits all charged to it": {"cut": {"l7r_lane": {"facts": T36_WHOLE}}, "items": T36_ITEMS,
        "data": [("l7r_lane", p, [h for h, ps in LOG if ("l7r_lane", p) in ps], "facts") for p in T36_SPLIT]},
}
