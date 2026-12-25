---
kind: adopted
title: one spec-cycle or spec-amend of the session's runs on a feature at a time
for: two drafters never write one feature's specs/ directory at once, so no amendment is half-overwritten or backed off, as 483's two spec-cycles were on 2026-12-09
measured: 2026-12-09
measurement: the first line (the prompt) of every spec-cycle and spec-amend transcript under ~/.claude/projects/*/*/subagents/ on 2026-12-09 - 227 transcripts, 665 to 9,872 bytes, median 1,888 - so FIRST_LINE_MAX (262,144) reads every prompt seen whole, 26 times the largest
command: for m in $(grep -l '"agentType":"spec-\(cycle\|amend\)"' ~/.claude/projects/*/*/subagents/agent-*.meta.json); do t=${m%.meta.json}.jsonl; [ -f "$t" ] && head -n1 "$t" | wc -c; done | sort -n | tail -1; make guard-log GUARD=pool-idle (the refusals and SPEC_CYCLE_OK escapes)
falsifier: a drafter's prompt longer than FIRST_LINE_MAX (its feature then unread, a second drafter let through); or a second drafter on one feature found running beside the first with no SPEC_CYCLE_OK line
threshold: 1 prompt past FIRST_LINE_MAX, or 1 such pair (GUESS)
cost: at a spec-cycle or spec-amend dispatch only, one listing of the session's subagents directory and a read of at most FIRST_LINE_MAX bytes and one meta file for each transcript moved within the window
last-audited: 2026-12-09
cadence-days: 30
covers: rust/guard/builders/src/guards/pool_idle_hooks/amending.rs
covers: FIRST_LINE_MAX
---
<!-- PROCESS: ONE_AGENT_PER_JOB.one_drafter_a_feature -->
477 T295 (`rust/guard/builders/src/guards/pool_idle_hooks/amending.rs`): the session's `Agent` dispatch of `spec-cycle` or `spec-amend` on a
feature is refused while another of its drafters of that feature runs (its meta file not `"finished": true`, its transcript moved
within `WINDOW_S`, 3,600 s, which `event-log-attribution-windows.md` names by name; the knob is this guard's, a GUESS past
spec-cycle's 45-minute ceiling). The feature is read from the running agent's prompt, the first line of its transcript, read at
most `FIRST_LINE_MAX` = 262,144 bytes so one huge first record never costs a Stop a whole transcript's read. The cap is a GUESS
knob; the measurement above found every prompt 9,872 bytes or less. Weighed: no cap (a transcript's first line is the prompt, but
a malformed file with no newline would be read whole); a tight cap near 10 KB (a longer brief would be read cut and its feature
missed). Written by 477 T295's repair (r437) after the lane's audit-register check named the constant (lane-372-1.log,
lane-373-2.log).
