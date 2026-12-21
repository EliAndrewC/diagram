---
kind: adopted
title: the guards' reading bounds and message budgets
for: a guard reads a command, a script or a transcript in bounded time, and its messages stay short enough to read on every call they ride
measured: 2026-11-23
measurement: MAX_VALUES 128: a lone loop of 64 values 10.8 ms, 128 44.7 ms, 256 171 ms (measured 2026-11-22); NOTICE_BUDGET 900 and REFUSE_BUDGET 1,800: the longest rendered notice 838 and refusal 1,777 characters (measured 2026-11-23, 451 T170); SCRIPT_BYTES 256 KiB in finished_run (the largest repository script 48,086 bytes, 2026-11-21); TAIL_BYTES 16 MiB (a 50 MB transcript scanned whole in 0.07 s, research R2); CONVENTION, kept from the Python: MESSAGE_FILE_BYTES, PARSE_LIMIT 10 s, SOUGHT_CHARS 300, SCRIPT_BYTES 1 MiB in tree/python.rs, MAX_BINDINGS 64, SEGMENT_KEPT 120; GUESS: REASON_WORDS 2 and REASON_CHARS 8 (an escape's reason), MIN_WORDS 3 (feature approval) and 4 (a task line's GM quote), WORDS 8 (once.rs), ASK_MIN 40; FIRST_STEP 4 KiB and MAX_STEP 64 KiB in agent_stall_hooks.rs (477 T303: the 470 transcripts a prompt read ended on lines of 2.1 KB at the median and 26.6 KB at most, and the guard went from 0.185 s to 0.064 s median a prompt, alternated, load 25-54, measured 2026-12-09); TAIL_STEP 64 KiB in checks/reply.rs, quadrupled until the reply is found (477 T322: the commit notice's reads of 45 plan reviews' replies fell from 276M to 62M instructions, measured 2026-12-09)
command: make audits (BACKFILL names any of these uncovered); grep -n 'const <NAME>:' in the files named in the prose
falsifier: a guard call past its hook timeout on a bound's input (the hookbench), a message cut that lost what its reader needed (message-check's FIDELITY), or an escape reason the bound let through that says nothing
threshold: a hook call over 1 s at p99 in make hookbench, or a FIDELITY finding on a budgeted message (GUESS)
cost: make hookbench (4 runs, 14.6 min in make task-time SINCE=24h, 2026-12-01T01:52Z to 2026-12-02T01:52Z, 196 tasks landed (the make-target rows of every task section summed)) and make guard-messages (62 runs, 26.0 min) measure them
last-audited: never
cadence-days: 30
covers: MAX_BINDINGS
covers: MAX_VALUES
covers: SCRIPT_BYTES
covers: MESSAGE_FILE_BYTES
covers: PARSE_LIMIT
covers: SEGMENT_KEPT
covers: SOUGHT_CHARS
covers: TAIL_BYTES
covers: REASON_CHARS
covers: REASON_WORDS
covers: NOTICE_BUDGET
covers: REFUSE_BUDGET
covers: MIN_WORDS
covers: WORDS
covers: ASK_MIN
covers: GLOB_LIMIT
covers: RANGE_MAX
covers: FIRST_STEP
covers: TAIL_STEP
covers: MAX_STEP
---

474 T04 (451 T260, 462 T260), the register's backfill, written 2026-12-02. `covers: WORDS` also names three non-numeric WORDS (house_style_delta.rs's word list, marked.rs's table, semantic search's number words); the detector reads names. Files: rust/guard/shared/tree_walk/src/tree/{bind,python}.rs, rust/guard/src/guards/{shell_check,readme,blocked_fetch,finished_run}_hooks*, shared/src/{context,escape,once}.rs, src/suite_tools/messages.rs, shared/src/guards/feature_approval_hooks.rs, rust/gate/crates/plan/src/plan/lint/task_line.rs, shared/src/builder_queue/policy/bundle.rs.

**Two readers' bounds added since (474 T40, 2026-12-02).** `GLOB_LIMIT` (0xFFF0, `rust/guard/shared/tree_walk/src/tree/marks.rs`, 467 T18):
the first character a glob's mark cannot carry, the marks living `GLOB_BASE` past each character in the Unicode private planes; a
glob holding one is read as one that may split, the safe reading. An encoding's edge, not a tuned number: no cost, and its falsifier
a command whose quoting the guard's tree walk misreads because of it. `RANGE_MAX` (100, `rust/gate/crates/plan/src/plan/record.rs`,
474 T01): the most tasks a range in an arbiter ask (`T10-T20`) is read as naming; a wider one is likelier a typo and is read as its
two ends alone. A GUESS: its falsifier an ask whose real range was wider and lost its middle tasks, threshold one. Both reached main
with no entry by the staged route, the gap 474 T40 closed.
