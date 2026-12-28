---
kind: adopted
title: the builders' context cap and handoff
for: a builder stops at 300k tokens of context and writes a handoff a fresh builder resumes from, so no builder runs in the slow, costly band past the cap
measured: 2026-11-25
measurement: 634 general-purpose builder transcripts since 2026-11-18 (61,271 turns since 11-19): turn speed 7.3 s per 1,000 output tokens under 300k, 7.8 over; per-turn cost about 2.5x from 100k to 300k and 1.6x more to 600k; 135 handoffs with a successor (107 at the cap), the fresh builder re-reading a median 3.7 min (p90 12.5) and 326k tokens before its first edit, 421 min in all against about 215 min the old builder would have spent running slower; tokens favor the handoff at every context (33% less at 300k, 62% less at 800k), time a wash within 2.5 min from 300k to 800k; re-audited the same day on the brief's size (docs/process/BUILDER_CONTEXT_CAP/measurements/2026-11-25/ctxcap/ and talk-measures/): of the 97 builders dispatched since 2026-11-24, 27 (28%) handed off, a brief of 4 or more jobs 52% of the time against 16-22% at 1-3, 4 or more files edited 39-45% against 22% at three or fewer
command: none yet - a read-only pass over the builder transcripts, context read as rust/guard/shared/lane_facts/src/context.rs reads it, its method in F449/port-talk-agenda.md item 12; the 2026-11-19 slow-band figure (14.8 against 11.9 s per 1,000 output tokens past 400k) is spec 451 FR-006's
falsifier: the re-read minutes stay past the slow-band minutes saved AND the handoff's tokens per landed task are no better than a builder let grow past the cap
threshold: handoff tokens per landed task at or above a grown builder's (today 33% below at 300k) while the re-read minutes exceed the slow-band minutes saved (today 421 against 215 over six days)
cost: make task-time's builder rows (a handoff's successor booked from its dispatch to its first edit)
last-audited: 2026-11-25
cadence-days: 14
covers: CAP_TOKENS
covers: CONTEXT_CAP_TOKENS
covers: rust/guard/command_rules/src/guards/context_cap_hooks.rs
covers: WRAP_UP_CEILING_TOKENS
covers: CEILING_TOKENS
covers: rust/guard/command_rules/src/guards/context_cap_hooks/band.rs
covers: UNEDITED_TOKENS
---

451 T12's guard stops a builder at `CAP_TOKENS` (300,000, a GUESS knob in spec FR-006) and has it write a handoff under
`.git/l7r-handoffs/`; 451 T237 split the claims round out of builders (`context_cap_hooks/split.rs`, the brief's `STOP POINT` line)
because the claims round was what ran builders out.

The audit of 2026-11-25 (agenda item 12) withdrew the session's proposal to move the cap to 600k: raising it buys little time and
costs tokens. The lever named is the re-read: handoffs that name what to read, and tasks sized to finish. Caveats: the band past
300k is small and survivor-biased (the guard refuses there), and long-context builders run the heaviest tasks.

The second audit of 2026-11-25 closed the talk's item 12 (`docs/process/process-decisions.md`, "The builders' context cap stays at 300k,
builders stay, and briefs are sized"): the cap stays at 300k on the figures above, and the handoffs are met at the brief instead -
what predicts one is the brief's jobs and files, not the cap (`builder-brief-sizing.md`, the SIZING rule of
`docs/instructions/builder-brief.md`).

THE WRAP-UP BAND (451 T417, 2026-11-27; `docs/process/process-decisions.md`, the cap's entry, "Amended 2026-11-27"): from the cap to
`WRAP_UP_CEILING_TOKENS` (340,000, a GUESS knob, `context_cap_hooks/band.rs`) a builder may still run its stop point's own steps -
the stop point's make targets, git status and diff, a read, the one plan review's dispatch and its handoff's Write (which since
451 T352 takes the file its brief names) - each pass logged under the guard's `wrap-up` rule, all else refused; past the ceiling
the guard is as before. Its own falsifier: a builder in the band for more than a few turns (the `wrap-up` passes of one agent in
`make guard-log GUARD=context-cap`), or a fresh builder measured cheaper than the band for the same remaining steps - then the
band narrows or goes. Of the night it answers, 2 of 3 capped builders (T315's, T325's) had only such steps left.

The next audit re-measures from `make task-time` once its per-turn data covers a week of builders, and adds the three-way
comparison's arm (b) (builders let grow), whose first figures are those above.

THE RE-MEASURE OF 2026-12-20 (499 T15, `docs/process/BUILDER_CONTEXT_CAP/measurements/2026-12-20/499-t15-builder-context/results.md`), left
for 499 T16 to decide on: of 502 builder sessions ended 2026-12-17 to 12-20, 97 met the cap (79 of 403 first sessions, 19.6%). File reads
through the shell (`cat`, `sed`, `head`) are 65.3% of what a capped session's context holds, every `make` target together under 9%, the
builder rules read at launch about 26 kB; whole-file reads returning over 20 kB are 21.1% of its tool results. A restart starts within a
minute and edits within 2 (median), but has read 127k tokens back in by then (p90 309k), and 16 of 70 met the cap again.

DECIDED 2026-12-20 (499 T16, `docs/process/BUILDER_CONTEXT_CAP/measurements/2026-12-20/499-t16-context-cut/results.md`): of the three cuts
on T15's transcripts, a smaller return from a read wins - a builder's whole read of a file over 8 kB refused before it runs, with half the
cut read back, keeps 67 of the 97 capped sessions under the cap and spends 6.5% less over all 502; the launch rules half as long keep 3
(3.2% less); every capped task split in two keeps all 97 but spends 5.5% more, and must be split before its size is known. Adopted and
filed as 499 T20, its bar a knob; reopened by T20's re-measure after a week live.

THE RE-MEASURE OF 2026-12-22 (501 T80, `docs/process/BUILDER_CONTEXT_CAP/measurements/2026-12-22/501-t80-context-cap-causes/results.md`):
of 646 builder sessions ended 2026-12-19 to 12-22, 108 passed the cap and 80 of them stopped with no hand-in. File reads are 61% of what
those 108 took in, own words 22%. T20's bar judges each file alone, and many small reads in one call pass it: since 2026-12-21, 4 of 179
opus-5-5 sessions passed the cap and 11 of 70 on opus-5-6 (491's fixes left out), an association, the tasks differing. Filed: 501 T84 (the
bar counts a call's reads together) and T85 (a notice at 200,000 tokens with nothing edited). The cap itself is left where it is; of 54
stops whose remaining work is known, 6 would fit in 340,000 tokens and 20 in 400,000.

`UNEDITED_TOKENS` = 200,000 (`context_cap_hooks/unedited.rs`, 501 T85): the context past which a builder with nothing edited is told so. Of the
builders at that size or more at their first edit 77% passed the cap, against 33% of those from 150,000 (that file's comment).
Too low where most of those told would have ended under the cap.
