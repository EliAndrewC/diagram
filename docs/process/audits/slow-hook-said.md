---
kind: adopted
title: the watchdog says a hook past 3 seconds with its slowest step, and the prompt takes what is owed from readings made beside the session
for: the GM no longer waits seconds at a prompt, and is no longer the one who finds a slow hook (he found the prompt's three times: 494 T93, 501 T08, S1549)
measured: 2026-12-25
measurement: 899 prompts of the coordinating session's transcript (its last 60 MB): l7r-hook UserPromptSubmit median 1.85 s, p90 3.74, longest 17.54; the guards' `(all)` rows of the same prompts median 1.65 s, the rest 0.13
command: awk -F'\t' '$2=="UserPromptSubmit" && $3=="(all)" && $6=="/diagram/.worktrees/coordinator" {print $4}' ~/.claude/guard-log/stop-timing*.tsv | sort -n | awk '{a[NR]=$1} END {print NR, a[int((NR+1)/2)], a[int(NR*.9)], a[NR]}'; grep -E '"event":"(wake|filing)".*"kind":"slow-hook"' /diagram/.git/l7r-lane/watchdog.jsonl | grep -oE '"event":"[a-z]+"' | sort | uniq -c; git -C /diagram grep -l '^watch: slow-hook' staging -- specs
falsifier: the coordinator's prompts still at a median over 0.5 s or a tenth of them over 1 s; or the slow-hook tasks the runner files are closed with nothing mended; or the GM names a slow hook that no task holds
threshold: either figure of the prompt over a week; more than half of a week's slow-hook tasks (GUESS)
cost: one detached reading a prompt and a Stop, the 0.6 to 0.9 s of a quiet minute the prompt spent before; the watchdog's read of at most 1 MB of each of two files a minute; one filing a cause
last-audited: never
cadence-days: 30
covers: SLOW_S
covers: QUIET_S
covers: SHARE
covers: DAY_LOST_S
covers: SLOW_N
covers: PROMPT_S
covers: LOST_S
covers: ROW_SECS
---

S1549. Code: `rust/guard/questions/src/guards/escalation_hooks/owed/reads.rs` and `rust/gate/crates/lane_watch/src/watchdog/hooks.rs`. The
rules are `prompt_reads_after` and `slow_hook_said` of STOP_HOOKS_TIME_BUDGET. S1803 (2026-12-26) put a share of a hook's runs in place of the
seconds together (`WORTH_S`), and left the runs of a stalled machine out. S1828 (2026-12-26) has promotion's
runner file each cause, with no wake (5 slow-hook wakes in the week before), from 1 slow run in 20 or 200 seconds in a day.
