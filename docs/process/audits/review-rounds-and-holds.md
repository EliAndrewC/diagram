---
kind: adopted
title: the review rounds' caps, pending windows and holds
for: a check gets a bounded number of rounds on one subject before the round arbiter rules, and a dispatch or plan hold that never returns stops counting
measured: 2026-09-12
measurement: SPEC_ROUND_CAP 5 is the GM's ruling of 2026-09-12; PLAN_ROUND_CAP 2 and ROUND_CAP 2 are the root CLAUDE.md's tripwire ("a check's third round on one subject"); HOLD_MAX_S 1,800 (a plan review returns in 1-4 min, the evening's 42); the rest are GUESS or CONVENTION: PENDING_S 60 and 120, WAVE_PENDING_S 1,800, WAVE_N 3 (agent_prefix) and 4 (wave_report), WAVE_S 10, CASCADE_RATIO 1 and CASCADE_MIN 10 (dispatches past one a changed line), TYPO_WORDS 3, BATCHES_FRESH_S 7,200, SAME_MESSAGE_S 5, IDLE_S 1,200, GLYPH_HOUR_S 3,600, SNAP_MAX_BYTES 2,000,000; audited 2026-12-25 (S1547): of 407 round rulings since 2026-11-25, 97 `continue` (24%), 308 `accept`, 2 `process-fault`, and of the 88 on plan rounds 6, 80 and 2 - under the threshold, the caps stand
command: the threshold's count, <from> thirty days back: find specs -name arbiter.jsonl -exec cat {} + | jq -r 'select((.trigger//""|startswith("round:")) and (.utc//"")>="<from>" and .ruling) | .ruling' | sort | uniq -c; the constants: make audits (BACKFILL names any of these uncovered); grep -n 'const <NAME>:' in the files named in the prose
falsifier: a round arbiter ruling `continue` on most of the rounds the caps send it (the cap is too low), or a check's rounds past the cap that kept finding real defects
threshold: the arbiter's log: more than half its tripwire rulings `continue` over thirty days (GUESS)
cost: plan review agents: 1,696.2 min, 19.2% of the tasks' side, 23.1 min blocking in make task-time SINCE=24h, 2026-12-01T01:52Z to 2026-12-02T01:52Z, 196 tasks landed (the make-target rows of every task section summed); arbiter agents 3.4 min
last-audited: 2026-12-25
cadence-days: 30
covers: ROUND_CAP
covers: PLAN_ROUND_CAP
covers: SPEC_ROUND_CAP
covers: PENDING_S
covers: WAVE_PENDING_S
covers: WAVE_N
covers: WAVE_S
covers: CASCADE_MIN
covers: CASCADE_RATIO
covers: HOLD_MAX_S
covers: SNAP_MAX_BYTES
covers: TYPO_WORDS
covers: BATCHES_FRESH_S
covers: SAME_MESSAGE_S
covers: IDLE_S
covers: GLYPH_HOUR_S
covers: SAID_MAX
---

474 T04 (451 T260, 462 T260), the register's backfill, written 2026-12-02. Files: rust/guard/session/src/guards/review_round_hooks.rs, rust/guard/shared/check_rounds/src/checks/{rounds,budget,arbiter,planhold,handle}.rs, rust/guard/session/src/guards/agent_prefix_hooks.rs, rust/gate/crates/plan/src/plan/sections.rs, rust/gate/crates/reviews/src/reviews/{checkpoint,glyph}.rs, rust/gate/crates/measure_session/src/measure/wave_report.rs. This is agenda item 13's "mandatory review checks' rounds" source: the caps are the rounds, and docs/process/reviews.md's occasions say when a round is owed at all.

`SAID_MAX`, 200 characters (`review_round_hooks/stale.rs`, S2255): how much of the gate's own words a notice on a failed ask shows. It is a display
width and decides nothing; too short where the cut takes the reason of the failure.
