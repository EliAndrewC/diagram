---
kind: adopted
title: the prompt's background-run launch search bounded to the logs written lately, tails first
for: a prompt carrying a background run's end no longer waits seconds while event-log-hooks reads every events log whole to find the run's launch
measured: 2026-12-21
measurement: every slow event-log-hooks prompt row checked (1.06 to 5.07 s at 12:19:40Z, 12:51:11Z, 13:09:29Z and 15:13:21Z, 2026-12-21) was a prompt carrying a `BgEnd`, matched by second against the events logs' `BgEnd` lines; the search read every log under `<git common dir>/l7r-events` whole with a per-line `contains` - 81 logs, 756 MB, the largest 117 MB (`ls -la` summed, 2026-12-21). 501 T08 passes over a log not written within FRESH_SECS (a day) and searches each log's last TAIL_BYTES (8 MB, in the same file) before reading any whole
command: grep the stop-timing rows: awk -F'\t' '$2=="UserPromptSubmit" && $3=="event-log-hooks"' ~/.claude/guard-log/stop-timing*.tsv, and the prompt's `(all)` rows 501 T08 adds beside them
falsifier: event-log-hooks still at or past 1.0 s on a prompt, or a `BgEnd` filed beside its prompt (no `t0`) whose launch line stands in a log written within the day
threshold: any such `BgEnd` in a week, or more than 1 slow event-log-hooks prompt row in 100 prompts (GUESS)
cost: none booked: two constants and a tail read inside the prompt's hook call
last-audited: 2026-12-25
cadence-days: 30
covers: FRESH_SECS
---

501 T08 (the prompt hook still slow after 494 T93), written 2026-12-21. Code: `rust/guard/shared/event_log/src/guards/event_log_hooks/launch.rs`.
A launch older than FRESH_SECS is no longer found: the harness stops a shell's background run at two hours, so a day leaves room for
a long agent's, and an agent's notice was skipped where its launch was found. The same task keeps the escalation guard's `landed:`
reads once a process (`rust/guard/shared/lane/src/wait_for.rs`, `read_once`), which adds no constant.

THE LOOK OF 2026-12-25 (S1560): the falsifier's first half held. In 30 hours 46 prompts waited a second or more for this guard and 13
waited over 3 s, the longest 7.1 s; 42 of the 46 carried a `BgEnd` (the rows matched by time to the events logs). 69 logs were written
within the day, so their tails alone were 372 MB and the logs whole 1,057 MB. The second half did not: all 1,603 `BgEnd` lines of 24
hours had their `t0`. So a launch's log is now kept as the launch returns, in `<git common dir>/l7r-events-dispatches/<session>.runs`, and the
notice reads that one log back from its end, 256 KB first (a GUESS): of 7,077 runs over six days half ended within 42 KB of their launch,
nine in ten within 283 KB, the farthest at 20 MB. The search of the tails stays for a launch that was not kept, and no log is read
whole by it any more. Turned down: a launch's place in the log kept as an offset, which `make events-refile` would make wrong.
Next look: 2027-01-24, by the command above; a `SubagentStart` row is another cause (S1560's plan section).
