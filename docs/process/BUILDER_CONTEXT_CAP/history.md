## 2026-11-20: the cap (451 T12, T13)

- **Weighed**: letting a builder run on in a growing context, against refusing its calls past a threshold so a fresh builder takes
  the task from a handoff file (spec 451 FR-006: past 400k builder calls ran 14.8 s per 1,000 output tokens, 11.9 s below,
  2026-11-19, 3,280 calls).
- **Taken**: `cap` at 300,000 as a GUESS between the window's two estimates (a 400k cap saving about 44 minutes, a 200k one about
  95), the handoff's Write its one exit (`handoff_exit`), and `builders_only` read from captured payloads (451 T12);
  `resume_refused`, a builder serving one task (451 T13), with `make context-ok AID= WHY=` as the session's per-agent permit.
- **Reopens**: if more than 10% of the builders reaching the cap over the last 50 landed tasks are measured cheaper run on than
  handed off (a GUESS; no source names a trigger).

## 2026-11-20: the read's 16 MiB (451 T12)

- **Weighed**: how far back the transcript is read for the builder's last call (451 T12's plan, D9): no source names an option
  weighed against the bound.
- **Taken**: `TAIL_BYTES`, the tail read backwards in 64 KiB steps to at most 16 MiB, both GUESS, a builder whose last call lies
  further back passing (`own_iteration`); the window's largest builder transcript, 50 MB scanned whole in 0.07 s (2026-11-20,
  research R2), the reason `own_iteration`'s.
- **Reopens**: if any builder's last call is counted further back than 16 MiB from its transcript's end (a count from the event
  log the plan review asked for when the knob is retuned, not yet made).

## 2026-11-21: the handoff's directory and the advisor row (451 T60, T68)

- **Weighed**: the call's working directory against the session's tree for the handoff's git directory, after T10's builder, its
  shell reset to the mirror, wrote its handoff in the mirror's `.git` (451 T60).
- **Taken**: the session's tree, the cwd's only where none resolves (`handoff_exit`).
- **Weighed**: the top-level usage of an advisor-carrying row against the builder's own last iteration: the top level sums the
  builder's two iterations, and 33 of the cap's 34 refusals since 451 T12 read such a row, each under the cap on the builder's
  last iteration (451 T68).
- **Taken**: the last iteration of type `message` (`own_iteration`).
- **Reopens**: if more than 5% of the handoffs over the last 50 landed tasks are written outside the session's tree's git
  directory, or of the cap's refusals over them are of a builder whose own last iteration is under the cap
  (a GUESS; no source names a trigger).

## 2026-11-23: the cap shared with the idle check (451 T193)

- **Weighed**: keeping the cap's value in the guard alone, against a shared constant the idle check reads. 451 T193 made the
  idle check name stalled builders with a wake; its plan's MODE 4 round (D10b) found a builder past the cap was told to be woken
  by `SendMessage`, the resume FR-006 refuses (observed 2026-11-23 in the replay's two capped builders, 451 T51's and 449
  T358's; 451 T193's plan section, its found-and-fixed item).
- **Taken**: the shared constant (`idle_shared`, `CAP_TOKENS` moved to the shared crate), so a builder past the cap is named for a
  fresh dispatch from its handoff, not a wake.
- **Reopens**: if more than 5% of the builders the idle check names over the last 50 landed tasks are named wrongly, a builder
  past the cap for a wake or one under it for a fresh dispatch (a GUESS; no source names a trigger).

## 2026-11-25: the cap kept at 300k; the claims round split out (451 T237)

- **Weighed**: raising the cap to 600k, or dropping builders for the session's own hands, against keeping 300k
  (`docs/process/process-decisions/part-3.md`, decided 2026-11-25 on the GM's pre-approval in
  `specs/503-top-level-tidy/rulings-2026-11-25.md`).
- **Taken**: 300k: over 634 builder transcripts the time was a wash from 300k to 800k and the tokens favored the handoff (`cap`).
- **Rejected**: 600k: it buys little time and costs tokens, a handoff's tokens 34% fewer at 300k and 65% fewer at 800k by `s3.txt`'s
  median rows. The audit entry's 33% and 62% (`docs/process/audits/declined-context-cap-600k.md`) name no row.
- **Weighed**: a code builder running its own claims round, against the session running it as a dispatch of its own: five 449 code
  builders and the 451 T218-T222 builder reached the cap and handed off, each costing a fresh builder 10 to 20 minutes (451 T237,
  the GM's go recorded in 451's `request.md`).
- **Taken**: `stop_point_split`, a code builder known by its brief's `STOP POINT` line, `SPLIT_OK` its escape.
- **Measurements**: the transcript pass of `measurements/2026-11-25/ctxcap/` (`s1.txt` to `s3.txt`).
- **Reopens**: if more than 10% of the builders over the last 50 landed tasks reach the cap and hand off, or more than 10% of the
  code builders over them pass a claims dispatch with `SPLIT_OK` (a GUESS; no source names a trigger).

## 2026-11-27: the wrap-up band (451 T417, T352, T427, T433, T436, T460; 461 T43)

- **Weighed**: the abrupt cutoff at the cap against a band where a builder may finish its stop point (the GM's question in 451
  T417's line), on the three builders `why.md` tells of under `wrap_up_band`: T315's, T325's, and T359's closing half (311k), which had
  two code fixes owed.
- **Taken**: `wrap_up_band` to `CEILING_TOKENS` 340,000, a GUESS; its reason is `why.md`'s. A redirect in the band lands only
  under `/tmp` or in the handoff (451 T427: `tail -n 0 x > rust/guard/src/a.rs` wrote a source file), placed by the shared walk
  once it read `>&` and a `cd`'s redirect (451 T433, T436), the band's two whole-command refusals then dropped (451 T460). `make
  builder-done` joined its targets once a fix or closing-half builder ran its own hand-in at its stop point (461 T43).
- **Weighed**: an exit for names ending `<agent id>.md` alone against also the file the brief names, after a build half could not
  write `<task>-build.md` (451 T352).
- **Taken**: the brief's names (`handoff_exit`), read from the brief rather than guessed from the task id.
- **Reopens**: if more than 10% of the builders entering the band over the last 50 landed tasks pass more than 10 `wrap-up` calls
  (`make guard-log GUARD=context-cap`; a GUESS, a bound from above where the guard log names no task), or a fresh builder is
  measured cheaper for the same steps.

## 2026-11-30 to 12-02: the report file and the headless builder (464 T104, 468 T92)

- **Weighed**: a builder's full report in its final message against a file with a three-line headline (464 T104); the exit refused
  the file past the cap.
- **Taken**: the report file under `l7r-reports/` in `handoff_exit`.
- **Weighed**: leaving the lane runner's headless fix-up builder outside the cap, which a guard keyed on `agent_id` never saw,
  against knowing it by `L7R_LANE_AGENT` and its `BUILDER-BRIEF` first prompt (468 T92).
- **Taken**: the headless builder as a builder (`builders_only`), its transcript the payload's own; 468 T87's live trial of the
  runner is where it was found.
- **Reopens**: if more than 5% of the builders' reports over the last 50 landed tasks are refused their file, or of the lane
  runner's builders over them pass the cap unread (a GUESS; no source names a trigger).

## 2026-12-01: the cap measured, kept at 300,000 (472 T01, T18)

- **Weighed**: retuning `CAP_TOKENS` on per-call speed by context (472 T01 (e)).
- **Taken**: 300,000 unchanged, its label GUESS made MEASURED (472 T18): speed was flat, 10 to 12 ms an output token from 50k to
  past 450k, agreeing with the 2026-11-25 figures.
- **Reopens**: if more than 10% of the builders over the last 50 landed tasks, measured as on 2026-12-01, run more than 10% slower
  an output token past 300k than below it (a GUESS; no source names a trigger).
- **Measurements**: `measurements/2026-12-01/472-t01-close/results.md` section (e); `measurements.jsonl` line 1.

## 2026-12-04: the `builder` agent (470 T103)

- **Weighed**: builders launching as `general-purpose`, loading both `CLAUDE.md` files, against a defined `builder` agent that
  omits them (470 T103). Its commit (5411a52e04) gives the cap's part: the guards that tell a builder from a check by its agent
  file, the context cap twice among them, ask one helper, `defined_check`, which never counts `builder` as a check; red first, the
  context-cap test had passed a `builder`-typed agent as a check.
- **Taken**: `builder` as a builder whatever its file (`builders_only`).
- **Reopens**: if more than 5% of the `builder`-typed agents over the last 50 landed tasks are passed as checks in the guard log
  (a GUESS; no source names a trigger).

## 2026-12-07: the ident written (481 T15, T16, T25)

- **Weighed**: keeping the knobs in the guards' knob table, against an ident of their own cited at each constant (481 T15), and
  where the root `CLAUDE.md`'s guard row for the context-cap guard would go (481 T16, T25).
- **Taken**: this ident: a knob stands with the decision it serves, where its value is compared with its constant, and no ident covered this
  one (481 FR-011; T15's plan section). The guard row, which T16 had archived, came here by T25; its words were taken out of this file at
  the conversion (500 T04, commit d47f2e1ebd).
- **Reopens**: a knob of the cap that comes to serve another decision. No source names a trigger.

## 2026-12-09: no fork or sub-agent (477 T341)

- **Weighed**: a briefed builder forking or starting sub-agents, against refusing it, after fix-up r434 (477 T341), whose end `why.md`
  tells under `no_sub_agent`.
- **Taken**: `no_sub_agent` for a code builder, a defined check of its tree passing, `SPLIT_OK` its escape.
- **Reopens**: if more than 10% of the code builders over the last 50 landed tasks pass a fork or sub-agent with `SPLIT_OK`
  (a GUESS; no source names a trigger).

## 2026-12-20: the builder's own task; the band's reads and wait (494 T59, T77, 497 T82)

- **Weighed**: reading a builder's task from its log lines and the trees' starts, against its own brief's marker alone (494 T59):
  two 491 T06 runner builders were told to write `l7r-handoffs/T08-<id>.md`, and a resume of repair r635's builder was refused as
  on T08.
- **Taken**: the brief's marker, else the runner's marker, a repair's naming none (`handoff_exit`, `resume_refused`).
- **Weighed**: the band's list of allowed steps against what builders were refused in it: `make wait-reply`, the one wait for the
  plan review it lets them dispatch (494 T77), and of 54 refusals in 19 of 60 tasks, read-only programs and the builder's Edit of
  its own plan section (497 T82).
- **Taken**: both in `wrap_up_band`; a code edit stays refused.
- **Reopens**: if more than 10% of the builders entering the band over the last 50 landed tasks are refused a step their stop
  point names, or more than 5% of the resumes over them are refused as on a task their builder never served
  (a GUESS; no source names a trigger).

## 2026-12-21: the conversion (500 T04)

- **Weighed**: the decision's old one-file layout against the card and its rules cited at each site, every behavior the guard's
  row described named as a rule.
- **Taken**: the nine rules of the card, measured by the guard log's firings by outcome. The task's commit and report name that measure and
  give no reason for it.
- **Reopens**: a rule of the card whose working the log's outcomes do not show. No source names a trigger.
- **Measurements**:
  - `measurements/results/2026-12-21T04-17-49Z/`: 330 firings on 2026-12-20, the whole log - 210 `wrap-up` passes, 58 band
    refusals, 42 handoff writes (19 handoff files, 13 report files), 7 `CONTEXT_OK` escapes, 1 refusal past the ceiling, 12
    resumes passed with no meta file or task: the band's passes and refusals are 268 of the 330, the band carrying most of what
    the guard judges.

## 2026-12-23: the claims commands leave the band (516 T19)

- **Weighed**: `wrap_up_band` letting `make claims-triage` and `make claims-owed` through as steps of the stop point, against a stop
  point that no longer has them.
- **Taken**: both are out of the band's list, and `stop_point_split`'s refusal names no claims command to run: the promotion asks
  which claims are owed (`docs/process/audits/builder-steps-taken-out.md`).
- **Reopens**: a claim owed by a builder's change is found on main with no promotion having listed it.

## 2026-12-19: a conversion reads less before it writes (495 T25, T61)

- **Weighed**: a conversion's builder reading every source and then writing; writing each part as its sources are read; reading by
  search in place of whole files.
- **Taken**: the last two, `conversion_reads_in_parts`: 495 T25 after trial 6, whose first builder reached 318,876 tokens with nothing
  written, and 495 T61 after trials 7 and 8.
- **Rejected**: reading first, for those three; another decision's directory as a model, 12,000 tokens each time in trials 7 and 8.
- **Reopens**: a format review naming a behavior or a reason lost because a source was read in part, or a conversion's builder that
  followed the rule and still passed the cap.

## 2026-12-20 to 12-22: a bar on a builder's reads (499 T16, T20, 501 T80, T84)

- **Weighed**: a bar on whole reads at 8,000 or 12,000 bytes, or launch rules half as long (499 T16); then the bar on each file alone,
  against one on a call's reads together at 8, 12 or 16 kB (501 T80).
- **Taken**: `call_reads_barred`, first on each whole read (499 T20), then on a call's reads together (501 T84), at 8,000 bytes both times.
- **Rejected**: 12,000 bytes, which would have kept 43 sessions where 8,000 kept 67; the shorter launch rules, which kept 3; the bar on
  each file alone, which let several reads in one call through, and a range as long as its file; refusing long ranges and `WHOLE_READ_OK`
  alone, about 8,000 tokens off a session's peak against 72,000.
- **Reopens**: the share of builders reaching the cap over the first 50 tasks landed after 501 T84 no lower than over the 50 before it, or
  the reads after a refusal costing more tokens than those they replaced (both a GUESS, to be read at the bar's first audit).
- **Measurements**:
  - 2026-12-20, 502 builder sessions (`measurements/2026-12-20/499-t16-context-cut/results.md`).
  - 2026-12-22, 646 builder sessions: held to 8,000 bytes a call, 14 of 54 stops would have finished under the cap, or 5 with half read
    back (`measurements/2026-12-22/501-t80-context-cap-causes/results.md`).

## 2026-12-25: what a builder reads, recorded here (528 T55)

- **Weighed**: this decision; `WHO_MAY_WRITE_WHERE`, whose guard carries the bar; `BUILDER_BRIEF_FROM_TOOLING`; an ident of the
  conversion's own, `CONVERSION_READS_BY_SEARCH`.
- **Taken**: this decision for both rules: each exists to keep a builder under `cap` (528 T55's plan section). That moving the cap would
  weigh them again is this entry's own reasoning.
- **Rejected**: `WHO_MAY_WRITE_WHERE`, which rules where a builder writes and shares the guard alone; `BUILDER_BRIEF_FROM_TOOLING`, since
  neither rule is a brief's; an ident of its own, since this one fits.
- **Reopens**: either rule kept for a reason other than a builder's context.

## 2026-12-25: the cap is a setting (499 T83)

- **Weighed**: the cap as a constant, moved by a task and a rebuild, or as a recorded setting.
- **Taken**: the setting `builder-context-cap`, in `cap`, its default the measured 300,000. `wrap_up_band` keeps its 40,000 past whatever
  cap is set.
- **Rejected**: the band's width as a setting too: nobody has asked to move it.
- **Reopens**: a cap is set at which the band no longer holds a stop point's steps.

## 2026-12-25: the read bar kept at its first audit (S1048)

- **Weighed**: the bar at 8,000 bytes as it stands, or at 12,000, since refusals of calls asking less than that cost a little more than they
  save, about 580 tokens a session.
- **Taken**: 8,000, in `call_reads_barred`. The share of builders reaching the cap fell, and the reads after a refusal cost less than those they
  replaced, so neither thing that would reopen it happened. Builders' tasks changed over the same days, so the fall is not shown to be the bar's.
- **Rejected**: 12,000 bytes, estimated in 499 T16 to keep far fewer builders under the cap; the audit could not measure what a bar deters.
- **Reopens**: as the entry of 2026-12-20 to 12-22 says, read again at the next audit.
- **Measurements**: `docs/process/BUILDER_CONTEXT_CAP/measurements/2026-12-25/s1048-read-bar-week/results.md`, 1,070 builder sessions under the bar.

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
