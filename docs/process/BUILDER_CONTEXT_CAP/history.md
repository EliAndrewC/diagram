## 2026-12-26: a builder far in with no edit is told (S1083)

- **Weighed**: leaving a builder to find the cap by itself; one notice at 200,000 tokens with nothing edited; a refusal there.
- **Taken**: the notice, in `unedited_told`. Of 62 builders at 200,000 tokens or more at their first edit 48 passed the cap, against 10 of
  259 under 100,000, and two of the slow tasks looked at on 2026-12-26 made their first edit past 265,000. An edit is what git says
  changed in the tree since the session began, since builders edit through the shell too.
  The read bar (the entries of 2026-12-20 to 12-22 and 2026-12-25) holds each call's reads; it leaves a task too big for one builder.
- **Rejected**: a refusal, since 14 of the 62 did finish under the cap, and a builder about to edit would be stopped.
- **Reopens**: of 20 builders told, as many pass the cap as the 77% that did untold.
- **Measurements**: `docs/process/BUILDER_CONTEXT_CAP/measurements/2026-12-22/501-t80-context-cap-causes/results.md`.

## 2026-12-26: every file a builder is ordered to read whole is let through (S1506)

- **Weighed**: cutting `common-end.md` back under 8,000 bytes, or letting through each file the rules order read whole.
- **Taken**: the second, in `call_reads_barred`. The brief's `Read first` line names `common-end.md`, and the file of the procedure a
  `PROCEDURE` line runs is not counted. The bar had refused 274 of 1,070 builder sessions on `common-end.md`, about 440 tokens and a second
  command each, and the two procedure files 133 times.
- **Rejected**: the cut, since the file grows with the rules and would pass the bar again.
- **Reopens**: a file the rules order read whole is refused again.
- **Measurements**: `docs/process/BUILDER_CONTEXT_CAP/measurements/2026-12-25/s1048-read-bar-week/results.md`.

## 2026-12-27: a higher bar while the context is small (S2211)

- **Weighed**: a further attempt after 499 T16, T20, 501 T80, T84, S1506 and S2002, not enough because of other reasons: the first four set
  one bar for every point of a builder's context, S1506 freed the rules' own files alone, and S2002 mended the turns of paper alone. The bar at 8,000 bytes at every point; a flat 12,000 or 24,000; or three times the bar while the builder's context is
  under a third of the cap.
- **Taken**: the last, in `call_reads_barred`. The bar was not enough for small tasks because the rule was too strict where the cap is
  far: over 353 builder sessions 2.6 calls each were refused, in 2.1 turns, and over 25 of 1 to 10 code lines 1.7 calls in 1.5 turns, none
  of which passed the cap. On the same refusals the new bar lets 60% and 56% through, and leaves 0.9 and 0.7 turns with one.
  With it `.claude/agents/builder.md` says how the opening's files are read, a call each in one message: 96% of openings were cut at the
  harness's 30,000 characters, and 1.2 turns went to reading them again.
- **Rejected**: a flat bar, turned down on 2026-12-25 for the builders it would let reach the cap: past a third of the cap nothing changes.
- **Reopens**: the share of builders past the cap over 12% (9.9% on 2026-12-27), or refusals of reads still in over 1.2 turns a task.
- **Measurements**: `docs/process/BUILDER_CONTEXT_CAP/measurements/2026-12-27/s2211-builder-turns/results.md`.

## 2026-12-27: handoffs measured against growing and against none (S2167)

- **Weighed**: the cap as it stands, a builder let grow, or jobs small enough to need no handoff (RN-134).
- **Taken**: the cap as it stands, in `cap`. Over 340 handoffs one saved 5.4 to 6.8 million tokens at the median and cost 2.7 minutes of a
  builder's time; speed is the same at every size of context. A task that needs none costs the same for each token it writes.
  Answers RN-134 with `cap`.
- **Rejected**: growing, which would have used 14% to 17% more of all builders' tokens. That is worked out, since no builder grew.
- **Reopens**: builders let past 340,000 tokens on purpose, which alone would show their work there; or time worth more than tokens.
- **Measurements**: `docs/process/BUILDER_CONTEXT_CAP/measurements/2026-12-27/s2167-four-measurements/results.md`, section 2.

## 2026-12-28: a file the brief gives to be read is no handoff to write (S1907, S1919)

- **Weighed**: the name `-rule.md` passed over by the cap alone; what stands in the file kept at each brief; or the file moved out of
  `l7r-handoffs/`.
- **Taken**: the last, in `handoff_exit`: the brief's file on the task's rule is `l7r-task-rules/<feature>-<tasks>.md`. The cap took every
  file of `l7r-handoffs/` that a brief names for the handoff to write, and the next brief wrote the rule over it: 503 T62, 503 T65 and
  S2225 each lost their handoff so, recovered from the transcript by hand. A conversion's source notes, named in the same way by
  a fix round's brief, are passed over by the cap by their name.
- **Rejected**: the first two, since four readers of that folder take a file named for the task as the builder's, and each would need
  the exception: the cap, the brief's `GO ON FROM IT`, the runner's `RESUME` line, and the check that a builder has ended.
- **Reopens**: a handoff found in `l7r-task-rules/`, or a builder told at the cap to write to a file its brief gave it to read.

## 2026-12-28: the handoff carries what was read (S2546)

- **Weighed**: a further attempt after S2167, not enough because of other reasons: that one measured whether to hand off, never what a
  handoff says. The cap raised; a code edit let through in the band where one step is left; or the handoff told what to hold.
- **Taken**: the last, in `handoff_exit`. Of 67 second and later builders in a day 38 followed a stop at the cap, 32.8 M of their 50.3 M of
  price. They did not begin from nothing: the middle one made its first edit at its fourth call. But no text asked a handoff for what was
  read, and the whole diff and files read before cost them up to 3.8 M.
- **Rejected**: raising the cap, which S2167 measured as dearer. An edit let through in the band: the seven successors with least left cost
  126 k to 289 k each, about what 8 to 18 calls cost at 310,000 tokens of context, so little or nothing is saved.
- **Reopens**: builders that go on from a handoff still spend over 8% of their price so (a GUESS).
- **Measurements**: `docs/process/BUILDER_CONTEXT_CAP/measurements/2026-12-28/s2546-second-builders/results.md`.

## 2026-12-28: the bar at 16,000 bytes, set by what a refusal costs (S2538, S2542)

- **Weighed**: a further attempt after 499 T16, T20, 501 T80, T84, S1048 and S2211, not enough because of other reasons: the first five never
  priced a refusal against the text it keeps out, and S2211 raised the early bar alone, while the late one went on to refuse 1.21 calls a
  builder in place of 0.49. The late bar at 8,000, 12,000, 16,000 or 24,000 bytes, the early one at 24,000 or none.
- **Taken**: 16,000 late and 24,000 early, in `call_reads_barred`. Over 297 builders a late refusal under 10,000 bytes cost more than it kept
  out, one to 16,000 about as much, and one past that a third. On the same refusals turns with one fall from 1.70 to 0.88, for 1,027 tokens
  more a builder, and none more passes the cap.
- **Rejected**: 24,000 late, whose last step lets in more price than it saves; and no early bar, whose refusals keep out three to five times
  their cost. Past the cap went 15.4% of builders after S2211, and the bar is not the cause: under one bar the share ran from 9% to 21% in 18
  hours, with the tasks. So S2211's looks end here, and that share is printed by `make builder-turns` and judged by no line.
- **Reopens**: turns with a read refused still over 1.2 a builder, or over 130,000 bytes read late (107,000 on 2026-12-28).
- **Measurements**: `docs/process/BUILDER_CONTEXT_CAP/measurements/2026-12-28/s2538-read-bar/results.md`.

## 2026-12-28: the read bar's refusals are budgeted a builder, not a day (S2246)

- **Weighed**: a further attempt after S2538, not enough because of other reasons: that one set the bar by a refusal's price and left it
  under the 10 refusals a day a guard is held to. A first look at `builder-confine` as a guard over that, 4,867 of its 6,396 for whole reads.
  Taking away what sends builders into it; taking the bar out; or a budget of its own.
- **Taken**: a budget of its own, in `call_reads_barred`: at most 1.2 turns with a read refused a builder, the line S2538 already watches.
  What sent builders into it was the bar at 8,000 bytes, which S2211 and S2538 have raised. What is left is what the bar is for: past
  16,000 bytes a refusal costs a third to a half of the text it keeps out. A count a day grows with the builders at work, 340 on 12-28,
  so any bar that refuses at all passes 10. That day: 0.69 turns a builder over the 16 tasks since the raise.
- **Rejected**: the bar taken out, against S2538's prices and the capped share S1048 measured; a further raise, which S2538 priced and
  turned down the same day; 10 a day kept, which would file this same look again with nothing new to weigh.
- **Reopens**: turns with a read refused over 1.2 a builder.
- **Measurements**: `docs/process/BUILDER_CONTEXT_CAP/measurements/2026-12-28/s2246-read-bar-refusals/results.md`.
