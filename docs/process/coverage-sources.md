# Where the process reviewer's notes are kept, and how the coverage ledger's items were counted (479 T02)

Load this file when: reading or checking `docs/process/coverage.jsonl`, the coverage ledger (plan D4), and asking why an item
is in it or why a passage outside the notes is not. Written by 479 T02's builder on 2026-12-06, at base `180af7bd54`; the figures
below were measured there, by the plan's commands (D2, D3).

## The notes' items (plan D3)

- GM blocks before T02: `grep -c 'SOURCE: GM NOTES -->$' docs/process/reviewer-notes.md` 94 openings,
  `grep -c 'END SOURCE -->$'` 92 closings - as D3 measured at 7bd19f67a2. The two blocks left open open at the moved file's
  lines 895 (the forty-ninth message) and 906 (the fiftieth), found by pairing each opening with the next line that closes or
  opens a block (893 and 904 at the 449 path: T01's header sentence added 2 lines).
- Each was closed by an `<!-- END SOURCE -->` line written immediately after its one quoted line, by an Edit anchored on the
  session's text after it (the guard took it, T16 having landed); no word of the GM's moved, and no escape was used. After:
  94 openings, 94 closings.
- Headings (`##` or `###`): 62; holding no block: 7, at the moved file's lines 56, 538, 571, 578, 625, 638 and 650 (D3's seven:
  "What the session found when it looked for the earlier version", "The incident, in order", "The same failure, twice more
  that day", "What he asks of the reviewer's design (his words, no more)", "The exchange and its context", "Added to his
  thirtieth message (the expedited route)" and "CORRECTION to the thirty-fourth entry"). No heading lies inside a block, and no
  `####` heading exists.
- Ids written: 101 (`RN-001` to `RN-101`, file order), 94 before a block's opening line and 7 after a blockless section's
  heading. The file's diff is 103 added lines (101 ids, 2 END markers) and none removed.
- The marker's other readers - `research_pointers.rs`'s `source_block`, `house_style_delta.rs`'s and `house_style_hooks.rs`'s
  `SOURCE_BLOCK` - each match from an opening comment to the next `END SOURCE` comment, so an id line before an opening lies
  outside every match and changes none of their readings (read from their patterns, not run). The two END markers do change
  what they mask: the session's text under the forty-ninth and fiftieth messages, masked until now as part of the run-on block,
  is now read as the session's; it holds no en-dash, em-dash or British spelling (checked by `grep`).

## Where else they are kept (plan D2)

The search, run again at `180af7bd54`:

```
git ls-files -z | xargs -0 perl -0777 -ne 'print "$ARGV\n" if -T $ARGV && /process[-\s]+reviewer/i'
```

84 files (D2 counted 85 at 92c70c6e22: 477's `tasks.md` matched then, by its T45 box, ticked into `tasks-done.md` since, which
still matches). Each match was printed with its line and read; 192 matched lines lie outside the notes and this feature's
files. Of those, 83 lines are recorded by an item, and the rest are left out by their kind.

The kinds left out are D2's four, (a) to (d), and two this builder added (the plan names no rule for them; its choice, in the
hand-in's `Decisions:`):

- (a) the notes file (its passages are items already) - every hit there, at the lines listed at the end.
- (b) this feature's own files, which describe the ledger, not a concern, but for the seeded-flaw row (D25).
- (c) a code comment that only cites a message of the notes as the source of the code beside it.
- (d) a line that names the reviewer only as a reader, or as a later feature or talk, with no concern of its own.
- (e) a copy: words that are already an item - a GM passage the notes hold, copied into another file; another file's passage
  given a row here, copied or restated (the GM's 2026-12-01 message on feature size, in eight features' `request.md` and
  `spec.md`); a plan review quoting the section it reviews; a measurement's data holding agents' transcripts of records kept
  elsewhere. Why: an item is a concern, and a copy holds no concern its original does not; the copy's file and line are listed
  here so a reader can check it.
- (f) a citation or pointer outside code: a record's line naming a notes message as the source it carries, or where the notes
  live, recording no concern of its own - (c)'s rule for a line that is not a code comment.

As D2 asks, a document recording a concern, or what was done or left open about one, has a row though it cites a message of
the notes (the done tasks and plan sections built for a message's concern, the audits of a knob kept for the reviewer), and so
does a line that says what the reviewer is to judge or decide, or what waits on it. A file whose concern is recorded in the
session's words with no GM block has its row by section (`port-talk-interrogations-draft.md`: one row a kind of question, and
one for the questions that fit no kind), or, with no sections, by line.

## The items kept elsewhere

| id | file | what it records |
|---|---|---|
| RN-102 | `docs/process/audits/builder-count.md` | named in D2: the builder count the GM's sixteenth message asked measured and settled, left at four with five on trial |
| RN-103 | `docs/process/audits/builder-reuse.md` | the builder-reuse knob, kept for the reviewer to affect and review |
| RN-104 | `docs/process/audits/check-tier-checks.md` | what the develop-to-main tier checks, for the reviewer to measure and evaluate |
| RN-105 | `docs/process/audits/land-tier-checks.md` | the tier's falsifier: the reviewer's figures naming the checks as the cause |
| RN-106 | `docs/process/audits/review-tier.md` | the review tier's setting and its findings counted by class, for the reviewer |
| RN-107 | `docs/records/measurements/2026-11-27/t536-record-readers/results.md` | the measurement made for the seventeenth and eighteenth messages |
| RN-108 | `docs/records/measurements/2026-12-06/468-t252-partial-rerun/results.md` | where a fix-up batch's 40+ minutes go, measured for the reviewer's concern |
| RN-109 | `docs/gm-rulings.md` | the official expedite route left to the reviewer to build |
| RN-110 | `docs/process/process-decisions.md` | the reviewer's categories of new task, and the tag task left for it to file or decline |
| RN-111 | `docs/process/process-decisions.md` | the prompt-cache rule, its measurement not yet made, the reviewer's measure and questions |
| RN-112 | `docs/process/process-decisions.md` | a stable system before a change of course, the first before the process reviewer |
| RN-113 | `docs/process/process-decisions.md` | one fix-up per batch, handed to the reviewer |
| RN-114 | `docs/process/process-decisions.md` | the combined repair builder, its cost left unmeasured |
| RN-115 | `docs/process/process-decisions.md` | the tooling run before the process reviewer, under stop rules |
| RN-116 | `docs/process/process-decisions.md` | HOOK_AND_GUARD_BRANCH, reopened by the reviewer's ruling |
| RN-117 | `rust/gate/crates/ci/src/ci/gated.rs` | the expedite's uses, for the reviewer to watch |
| RN-118 | `rust/gate/crates/task/src/task_add/fold.rs` | named in D2: when to require or default to folding is the reviewer's question |
| RN-119 | `scripts/container/builder-brief.md` | the builder-reuse knob, for the reviewer to affect |
| RN-120 | `specs/449-rust-codebase/port-talk-handoff.md` | the agenda of the reviewer talk: lane defects, the builder-priority drift, the builder count |
| RN-121 | `specs/449-rust-codebase/port-talk-interrogations-draft.md` | catalog kind 1 |
| RN-122 | `specs/449-rust-codebase/port-talk-interrogations-draft.md` | catalog kind 2 |
| RN-123 | `specs/449-rust-codebase/port-talk-interrogations-draft.md` | catalog kind 3 |
| RN-124 | `specs/449-rust-codebase/port-talk-interrogations-draft.md` | catalog kind 4 |
| RN-125 | `specs/449-rust-codebase/port-talk-interrogations-draft.md` | catalog kind 5 |
| RN-126 | `specs/449-rust-codebase/port-talk-interrogations-draft.md` | catalog kind 6 |
| RN-127 | `specs/449-rust-codebase/port-talk-interrogations-draft.md` | catalog kind 7 |
| RN-128 | `specs/449-rust-codebase/port-talk-interrogations-draft.md` | catalog kind 8 |
| RN-129 | `specs/449-rust-codebase/port-talk-interrogations-draft.md` | catalog kind 9 |
| RN-130 | `specs/449-rust-codebase/port-talk-interrogations-draft.md` | catalog kind 10 |
| RN-131 | `specs/449-rust-codebase/port-talk-interrogations-draft.md` | catalog kind 11 |
| RN-132 | `specs/449-rust-codebase/port-talk-interrogations-draft.md` | catalog kind 12 |
| RN-133 | `specs/449-rust-codebase/port-talk-interrogations-draft.md` | catalog kind 13 |
| RN-134 | `specs/449-rust-codebase/port-talk-interrogations-draft.md` | catalog kind 14 |
| RN-135 | `specs/449-rust-codebase/port-talk-interrogations-draft.md` | catalog kind 15 |
| RN-136 | `specs/449-rust-codebase/port-talk-interrogations-draft.md` | catalog kind 16 |
| RN-137 | `specs/449-rust-codebase/port-talk-interrogations-draft.md` | catalog kind 17 |
| RN-138 | `specs/449-rust-codebase/port-talk-interrogations-draft.md` | catalog kind 18 |
| RN-139 | `specs/449-rust-codebase/port-talk-interrogations-draft.md` | catalog kind 19 |
| RN-140 | `specs/449-rust-codebase/port-talk-interrogations-draft.md` | catalog kind 20 |
| RN-141 | `specs/449-rust-codebase/port-talk-interrogations-draft.md` | the questions that fit no kind |
| RN-142 | `specs/451-time-retro-and-efficiency/archive/plan-done/057-T36-T530.md` | T522, built for the eighth message's concern |
| RN-143 | `specs/451-time-retro-and-efficiency/archive/plan-done/062-T513-T537.md` | T528, built for the eighth message's concern |
| RN-144 | `specs/451-time-retro-and-efficiency/archive/plan-done/062-T513-T537.md` | T529, built for the eighth message's concern |
| RN-145 | `specs/451-time-retro-and-efficiency/archive/plan-done/062-T513-T537.md` | T532, built for the fifteenth message's concern |
| RN-146 | `specs/451-time-retro-and-efficiency/archive/plan-done/063-T536-T536.md` | T536, measured for the seventeenth and eighteenth messages |
| RN-147 | `specs/451-time-retro-and-efficiency/archive/tasks-done/009-T467-T517.md` | T512, figures for the GM to judge whether a reviewer would need them |
| RN-148 | `specs/451-time-retro-and-efficiency/archive/tasks-done/010-T518-T539.md` | T532 done |
| RN-149 | `specs/451-time-retro-and-efficiency/archive/tasks-done/010-T518-T539.md` | T536 done |
| RN-150 | `specs/451-time-retro-and-efficiency/request.md` | the GM: the figures to prepare the discussion of what a reviewer would need |
| RN-151 | `specs/461-landing-lane/archive/plan-done/010-T126-T126.md` | D19, the knobs for the reviewer to consider |
| RN-152 | `specs/461-landing-lane/archive/plan-done/010-T126-T126.md` | D23, the counts for the GM and the reviewer |
| RN-153 | `specs/461-landing-lane/archive/plan-done/012-T35-T153.md` | T35, the builder count, measured |
| RN-154 | `specs/461-landing-lane/archive/tasks-done/001-T01-T59.md` | T35 done |
| RN-155 | `specs/461-landing-lane/archive/tasks-done/002-T60-T152.md` | T143, each promise ruling counted for the reviewer |
| RN-156 | `specs/461-landing-lane/archive/tasks-done/003-T153-T173.md` | T170, the official expedite route left the reviewer's |
| RN-157 | `specs/461-landing-lane/archive/tasks-done/004-T135-T172.md` | T172, findings counted by class for the reviewer |
| RN-158 | `specs/461-landing-lane/archive/tasks-done/086-T224-T224.md` | T224, from the GM's question on a hook against promises |
| RN-159 | `specs/461-landing-lane/plan.md` | D12, reopened if the reviewer wants the comparison standing |
| RN-160 | `specs/461-landing-lane/plan.md` | the review-tier knob, for the reviewer to move |
| RN-161 | `specs/461-landing-lane/request.md` | the GM: knobs and measurements so the eventual reviewer can adjust them |
| RN-162 | `specs/461-landing-lane/request.md` | the official expedite route, the reviewer's to build |
| RN-163 | `specs/461-landing-lane/request.md` | the GM: does the reviewer hold a hook against promises in place of tooling fixes |
| RN-164 | `specs/461-landing-lane/spec.md` | US7, knobs and counts for the GM and the reviewer |
| RN-165 | `specs/461-landing-lane/spec.md` | the requirements built on the reviewer's concerns |
| RN-166 | `specs/461-landing-lane/spec.md` | the reviewer's own feature, T512's figures its first data |
| RN-167 | `specs/462-efficiency-backlog/request.md` | the GM: with no reviewer yet he must be it |
| RN-168 | `specs/462-efficiency-backlog/spec.md` | named in D2: FR-005 |
| RN-169 | `specs/462-efficiency-backlog/tasks-done.md` | T562, disk metrics the sixth message asked for |
| RN-170 | `specs/462-efficiency-backlog/tasks-done.md` | T588, the builder-reuse knob |
| RN-171 | `specs/463-develop-branch-layout/migration.md` | the system made stable before the process reviewer |
| RN-172 | `specs/463-develop-branch-layout/spec.md` | US2, its counts to the GM and the reviewer |
| RN-173 | `specs/463-develop-branch-layout/spec.md` | FR-006, the base a knob the reviewer can reach |
| RN-174 | `specs/464-develop-to-main-tier/archive/tasks-done/001-T01-T21.md` | T06, findings counted by class for the reviewer |
| RN-175 | `specs/464-develop-to-main-tier/spec.md` | what runs at develop-to-main, for the reviewer to measure and evaluate |
| RN-176 | `specs/467-guard-hook-correctness/request.md` | the GM: features kept small until the reviewer measures what size costs |
| RN-177 | `specs/470-builder-throughput/gm-review.jsonl` | named in D2 |
| RN-178 | `specs/476-step-11-shakedown/gm-review.jsonl` | named in D2 |
| RN-179 | `specs/477-lane-builder-followups/spec.md` | a large feature's cost, passed to the reviewer |
| RN-180 | `specs/477-lane-builder-followups/spec.md` | the question left the reviewer's, no task here |
| RN-181 | `specs/477-lane-builder-followups/tasks-done.md` | T03, withdrawn for the reviewer's question |
| RN-182 | `specs/477-lane-builder-followups/tasks-done.md` | T25, folding told, never refused, the reviewer's question |
| RN-183 | `specs/477-lane-builder-followups/tasks-done.md` | T45, judged later by the reviewer as HOOK_AND_GUARD_BRANCH |

The seeded-flaw calibration test (plan D25, FR-029): RN-184, sourced from `specs/479-process-idents/request.md`, its "Amendment
2: how a self-assessment is run (2026-12-07)", where the GM asks that it be MENTIONED "in some way that ensures it is captured
and not forgotten"; T14, deferred.

## Every matched line outside the notes and this feature's files

| file:line | recorded as |
|---|---|
| `.claude/agents/escalation-check.md:201` | (d) make audit's counts named as for the reviewer |
| `Makefile:941` | (d) tier-findings' help text: the reviewer's figures |
| `docs/process/audits/builder-count.md:17` | RN-102 |
| `docs/process/audits/builder-reuse.md:21` | RN-103 |
| `docs/process/audits/check-tier-checks.md:27` | RN-104 |
| `docs/process/audits/land-tier-checks.md:8` | RN-105 |
| `docs/process/audits/review-tier.md:24` | RN-106 |
| `docs/records/measurements/2026-11-27/t536-record-readers/results.md:3` | RN-107 |
| `docs/records/measurements/2026-11-28/long-task-minutes/data.json:1` | (e) a measurement's data: agents' transcripts copying records kept elsewhere |
| `docs/records/measurements/2026-11-28/long-task-minutes/index.json:1` | (e) a measurement's data: agents' transcripts copying records kept elsewhere |
| `docs/records/measurements/2026-11-28/long-task-minutes/reviews.json:1` | (e) a measurement's data: agents' transcripts copying records kept elsewhere |
| `docs/records/measurements/2026-12-06/468-t252-partial-rerun/results.md:27` | RN-108 |
| `docs/gm-rulings.md:176` | RN-109 |
| `docs/generated/make-targets.html:307` | (d) tier-findings' help text: the reviewer's figures |
| `docs/process/process-decisions.md:1357` | RN-111 |
| `docs/process/process-decisions.md:1370` | RN-112 |
| `docs/process/process-decisions.md:1406` | RN-113 |
| `docs/process/process-decisions.md:1465` | RN-114 |
| `docs/process/process-decisions.md:1501` | RN-115 |
| `docs/process/process-decisions.md:1503` | RN-115 |
| `docs/process/process-decisions.md:1617` | RN-116 |
| `docs/process/process-decisions.md:640` | RN-110 |
| `docs/process/process-decisions.md:642` | RN-110 |
| `docs/process/process-decisions.md:656` | RN-110 |
| `docs/process/process-decisions.md:674` | RN-110 |
| `rust/gate/crates/ci/src/ci/gated.rs:57` | RN-117 |
| `rust/gate/crates/measure/src/measure/task_time/models.rs:1` | (c) a code comment citing the GM's message as the source of the code beside it |
| `rust/gate/crates/measure/src/measure/task_time/turns.rs:1` | (c) a code comment citing the GM's message as the source of the code beside it |
| `rust/gate/crates/measure/src/measure/tier_counts.rs:2` | (d) a module doc: figures for the GM and the reviewer |
| `rust/gate/crates/measure/src/measure/tier_findings.rs:3` | (d) a module doc: figures for the GM and the reviewer |
| `rust/gate/crates/reviews/src/reviews/tier_review.rs:881` | (d) a module doc: figures for the GM and the reviewer |
| `rust/gate/crates/task/src/task_add/fold.rs:8` | RN-118 |
| `rust/guard/shared/src/tiers.rs:143` | (c) a code comment citing the GM's message as the source of the code beside it |
| `scripts/container/builder-brief.md:82` | RN-119 |
| `specs/449-rust-codebase/port-talk-handoff.md:122` | (f) a pointer to the notes |
| `specs/449-rust-codebase/port-talk-handoff.md:23` | RN-120 |
| `specs/449-rust-codebase/port-talk-handoff.md:73` | (f) a pointer to the notes |
| `specs/449-rust-codebase/port-talk-interrogations-draft.md:1` | RN-121 to RN-141 (the catalog's header; its sections are the rows) |
| `specs/449-rust-codebase/port-talk-interrogations-draft.md:5` | RN-121 to RN-141 (the catalog's header; its sections are the rows) |
| `specs/451-time-retro-and-efficiency/archive/plan-done/057-T36-T530.md:97` | RN-142 |
| `specs/451-time-retro-and-efficiency/archive/plan-done/062-T513-T537.md:168` | RN-143 |
| `specs/451-time-retro-and-efficiency/archive/plan-done/062-T513-T537.md:200` | RN-144 |
| `specs/451-time-retro-and-efficiency/archive/plan-done/062-T513-T537.md:321` | RN-145 |
| `specs/451-time-retro-and-efficiency/archive/plan-done/063-T536-T536.md:3` | RN-146 |
| `specs/451-time-retro-and-efficiency/archive/plan-review/087-T530-T537.json:27` | (e) a plan review quoting a section heading that is a row |
| `specs/451-time-retro-and-efficiency/archive/plan-review/087-T530-T537.json:497` | (e) a plan review quoting a section heading that is a row |
| `specs/451-time-retro-and-efficiency/archive/plan-review/087-T530-T537.json:545` | (e) a plan review quoting a section heading that is a row |
| `specs/451-time-retro-and-efficiency/archive/plan-review/087-T530-T537.json:57` | (e) a plan review quoting a section heading that is a row |
| `specs/451-time-retro-and-efficiency/archive/plan-review/087-T530-T537.json:591` | (d) the reviewer named as one more reader whose reads go unmeasured |
| `specs/451-time-retro-and-efficiency/archive/plan-review/087-T530-T537.json:618` | (e) a plan review quoting a section heading that is a row |
| `specs/451-time-retro-and-efficiency/archive/tasks-done/009-T467-T517.md:126` | (f) a batch's verify line: what records it carried |
| `specs/451-time-retro-and-efficiency/archive/tasks-done/009-T467-T517.md:129` | RN-147 |
| `specs/451-time-retro-and-efficiency/archive/tasks-done/010-T518-T539.md:11` | (f) a batch's verify line: what records it carried |
| `specs/451-time-retro-and-efficiency/archive/tasks-done/010-T518-T539.md:14` | (f) a batch's verify line: what records it carried |
| `specs/451-time-retro-and-efficiency/archive/tasks-done/010-T518-T539.md:17` | (f) a batch's verify line: what records it carried |
| `specs/451-time-retro-and-efficiency/archive/tasks-done/010-T518-T539.md:43` | RN-148 |
| `specs/451-time-retro-and-efficiency/archive/tasks-done/010-T518-T539.md:5` | (f) a batch's verify line: what records it carried |
| `specs/451-time-retro-and-efficiency/archive/tasks-done/010-T518-T539.md:53` | RN-149 |
| `specs/451-time-retro-and-efficiency/request.md:493` | RN-150 |
| `specs/451-time-retro-and-efficiency/request.md:529` | (f) a citation of a notes message |
| `specs/451-time-retro-and-efficiency/request.md:535` | (f) a citation of a notes message |
| `specs/451-time-retro-and-efficiency/request.md:539` | (e) a GM passage the notes hold |
| `specs/451-time-retro-and-efficiency/request.md:547` | (e) a GM passage the notes hold |
| `specs/461-landing-lane/archive/plan-done/010-T126-T126.md:258` | RN-151 |
| `specs/461-landing-lane/archive/plan-done/010-T126-T126.md:492` | RN-152 |
| `specs/461-landing-lane/archive/plan-done/010-T126-T126.md:493` | RN-152 |
| `specs/461-landing-lane/archive/plan-done/012-T35-T153.md:143` | RN-153 |
| `specs/461-landing-lane/archive/plan-done/012-T35-T153.md:177` | RN-153 |
| `specs/461-landing-lane/archive/plan-review/006-T35-T42.json:128` | (e) a plan review restating a plan decision or the GM words it cites |
| `specs/461-landing-lane/archive/plan-review/006-T35-T42.json:15` | (e) a plan review restating a plan decision or the GM words it cites |
| `specs/461-landing-lane/archive/plan-review/006-T35-T42.json:225` | (e) a plan review restating a plan decision or the GM words it cites |
| `specs/461-landing-lane/archive/plan-review/006-T35-T42.json:309` | (e) a plan review restating a plan decision or the GM words it cites |
| `specs/461-landing-lane/archive/plan-review/006-T35-T42.json:330` | (e) a plan review restating a plan decision or the GM words it cites |
| `specs/461-landing-lane/archive/plan-review/006-T35-T42.json:389` | (e) a plan review restating a plan decision or the GM words it cites |
| `specs/461-landing-lane/archive/plan-review/006-T35-T42.json:404` | (e) a plan review restating a plan decision or the GM words it cites |
| `specs/461-landing-lane/archive/plan-review/006-T35-T42.json:451` | (e) a plan review restating a plan decision or the GM words it cites |
| `specs/461-landing-lane/archive/plan-review/006-T35-T42.json:478` | (e) a plan review restating a plan decision or the GM words it cites |
| `specs/461-landing-lane/archive/plan-review/008-T54-T67.json:395` | (e) a plan review restating a plan decision or the GM words it cites |
| `specs/461-landing-lane/archive/plan-review/008-T54-T67.json:503` | (e) a plan review restating a plan decision or the GM words it cites |
| `specs/461-landing-lane/archive/plan-review/013-T95-T104.json:181` | (e) a plan review restating a plan decision or the GM words it cites |
| `specs/461-landing-lane/archive/plan-review/013-T95-T104.json:445` | (e) a plan review restating a plan decision or the GM words it cites |
| `specs/461-landing-lane/archive/plan-review/013-T95-T104.json:543` | (e) a plan review restating a plan decision or the GM words it cites |
| `specs/461-landing-lane/archive/plan-review/016-T126-T130.json:127` | (e) a plan review restating a plan decision or the GM words it cites |
| `specs/461-landing-lane/archive/plan-review/016-T126-T130.json:227` | (e) a plan review restating a plan decision or the GM words it cites |
| `specs/461-landing-lane/archive/plan-review/016-T126-T130.json:285` | (e) a plan review restating a plan decision or the GM words it cites |
| `specs/461-landing-lane/archive/plan-review/016-T126-T130.json:338` | (e) a plan review restating a plan decision or the GM words it cites |
| `specs/461-landing-lane/archive/plan-review/016-T126-T130.json:494` | (e) a plan review restating a plan decision or the GM words it cites |
| `specs/461-landing-lane/archive/plan-review/016-T126-T130.json:596` | (e) a plan review restating a plan decision or the GM words it cites |
| `specs/461-landing-lane/archive/tasks-done/001-T01-T59.md:99` | RN-154 |
| `specs/461-landing-lane/archive/tasks-done/002-T60-T152.md:156` | RN-155 |
| `specs/461-landing-lane/archive/tasks-done/003-T153-T173.md:12` | RN-156 |
| `specs/461-landing-lane/archive/tasks-done/004-T135-T172.md:16` | RN-157 |
| `specs/461-landing-lane/archive/tasks-done/086-T224-T224.md:3` | RN-158 |
| `specs/461-landing-lane/plan-review.json:1015` | (e) a plan review restating a plan decision or the GM words it cites |
| `specs/461-landing-lane/plan-review.json:1109` | (e) a plan review restating a plan decision or the GM words it cites |
| `specs/461-landing-lane/plan-review.json:1318` | (e) a plan review restating a plan decision or the GM words it cites |
| `specs/461-landing-lane/plan-review.json:1456` | (e) a plan review restating a plan decision or the GM words it cites |
| `specs/461-landing-lane/plan-review.json:1468` | (e) a plan review restating a plan decision or the GM words it cites |
| `specs/461-landing-lane/plan-review.json:1544` | (e) a plan review restating a plan decision or the GM words it cites |
| `specs/461-landing-lane/plan-review.json:1668` | (e) a plan review restating a plan decision or the GM words it cites |
| `specs/461-landing-lane/plan-review.json:2274` | (e) a plan review restating a plan decision or the GM words it cites |
| `specs/461-landing-lane/plan.md:539` | RN-159 |
| `specs/461-landing-lane/plan.md:719` | RN-160 |
| `specs/461-landing-lane/request.md:119` | (e) a GM passage the notes hold |
| `specs/461-landing-lane/request.md:144` | RN-161 |
| `specs/461-landing-lane/request.md:17` | (d) the reviewer named as a later talk, no concern |
| `specs/461-landing-lane/request.md:183` | (e) a GM passage the notes hold |
| `specs/461-landing-lane/request.md:235` | RN-162 |
| `specs/461-landing-lane/request.md:251` | (e) a GM passage the notes hold |
| `specs/461-landing-lane/request.md:255` | (e) a GM passage the notes hold |
| `specs/461-landing-lane/request.md:257` | (e) a GM passage the notes hold |
| `specs/461-landing-lane/request.md:267` | (e) a GM passage the notes hold |
| `specs/461-landing-lane/request.md:27` | (f) a citation of a notes message |
| `specs/461-landing-lane/request.md:273` | (e) a GM passage the notes hold |
| `specs/461-landing-lane/request.md:275` | (e) a GM passage the notes hold |
| `specs/461-landing-lane/request.md:312` | (e) a GM passage the notes hold |
| `specs/461-landing-lane/request.md:348` | RN-163 |
| `specs/461-landing-lane/request.md:42` | (e) a GM passage the notes hold |
| `specs/461-landing-lane/request.md:52` | (d) the reviewer named as a later talk, no concern |
| `specs/461-landing-lane/spec.md:146` | RN-164 |
| `specs/461-landing-lane/spec.md:149` | RN-164 |
| `specs/461-landing-lane/spec.md:168` | RN-164 |
| `specs/461-landing-lane/spec.md:175` | RN-164 |
| `specs/461-landing-lane/spec.md:176` | RN-164 |
| `specs/461-landing-lane/spec.md:208` | RN-165 |
| `specs/461-landing-lane/spec.md:213` | RN-165 |
| `specs/461-landing-lane/spec.md:227` | RN-165 |
| `specs/461-landing-lane/spec.md:289` | RN-165 |
| `specs/461-landing-lane/spec.md:300` | RN-165 |
| `specs/461-landing-lane/spec.md:305` | RN-165 |
| `specs/461-landing-lane/spec.md:347` | RN-166 |
| `specs/461-landing-lane/spec.md:397` | (f) review history citing a notes message |
| `specs/462-efficiency-backlog/request.md:122` | (e) a GM passage the notes hold |
| `specs/462-efficiency-backlog/request.md:126` | (e) a GM passage the notes hold |
| `specs/462-efficiency-backlog/request.md:144` | (e) a GM passage the notes hold |
| `specs/462-efficiency-backlog/request.md:16` | (e) a GM passage the notes hold |
| `specs/462-efficiency-backlog/request.md:186` | RN-167 |
| `specs/462-efficiency-backlog/request.md:21` | (e) the proposal FR-005 (a row) was written from |
| `specs/462-efficiency-backlog/request.md:6` | (d) the reviewer named as a later feature, no concern |
| `specs/462-efficiency-backlog/request.md:71` | (e) a GM passage the notes hold |
| `specs/462-efficiency-backlog/spec.md:24` | (f) a citation of notes messages |
| `specs/462-efficiency-backlog/spec.md:45` | RN-168 |
| `specs/462-efficiency-backlog/spec.md:52` | (e) FR-005 (a row) restated |
| `specs/462-efficiency-backlog/tasks-done.md:268` | RN-169 |
| `specs/462-efficiency-backlog/tasks-done.md:342` | RN-170 |
| `specs/462-efficiency-backlog/tasks.md:18` | (e) FR-005 (a row) restated |
| `specs/463-develop-branch-layout/migration.md:661` | RN-171 |
| `specs/463-develop-branch-layout/migration.md:680` | RN-171 |
| `specs/463-develop-branch-layout/migration.md:686` | RN-171 |
| `specs/463-develop-branch-layout/request.md:18` | (d) the reviewer named as a later talk, no concern |
| `specs/463-develop-branch-layout/request.md:39` | (e) a GM passage the notes hold |
| `specs/463-develop-branch-layout/spec.md:123` | RN-173 |
| `specs/463-develop-branch-layout/spec.md:124` | RN-173 |
| `specs/463-develop-branch-layout/spec.md:197` | (f) review history citing FR-006 (a row) |
| `specs/463-develop-branch-layout/spec.md:80` | RN-172 |
| `specs/464-develop-to-main-tier/archive/tasks-done/001-T01-T21.md:18` | RN-174 |
| `specs/464-develop-to-main-tier/spec.md:116` | RN-175 |
| `specs/467-guard-hook-correctness/request.md:4` | (e) the GM's passage of 2026-12-01 on feature size, its row in 467's request.md, or the session's restatement of it |
| `specs/467-guard-hook-correctness/request.md:9` | RN-176 |
| `specs/467-guard-hook-correctness/spec.md:21` | (e) the GM's passage of 2026-12-01 on feature size, its row in 467's request.md, or the session's restatement of it |
| `specs/468-landing-lane-pipeline/request.md:4` | (e) the GM's passage of 2026-12-01 on feature size, its row in 467's request.md, or the session's restatement of it |
| `specs/468-landing-lane-pipeline/request.md:9` | (e) the GM's passage of 2026-12-01 on feature size, its row in 467's request.md, or the session's restatement of it |
| `specs/468-landing-lane-pipeline/spec.md:21` | (e) the GM's passage of 2026-12-01 on feature size, its row in 467's request.md, or the session's restatement of it |
| `specs/469-flaky-red-tests/request.md:4` | (e) the GM's passage of 2026-12-01 on feature size, its row in 467's request.md, or the session's restatement of it |
| `specs/469-flaky-red-tests/request.md:9` | (e) the GM's passage of 2026-12-01 on feature size, its row in 467's request.md, or the session's restatement of it |
| `specs/469-flaky-red-tests/spec.md:21` | (e) the GM's passage of 2026-12-01 on feature size, its row in 467's request.md, or the session's restatement of it |
| `specs/470-builder-throughput/gm-review.jsonl:1` | RN-177 |
| `specs/470-builder-throughput/request.md:4` | (e) the GM's passage of 2026-12-01 on feature size, its row in 467's request.md, or the session's restatement of it |
| `specs/470-builder-throughput/request.md:9` | (e) the GM's passage of 2026-12-01 on feature size, its row in 467's request.md, or the session's restatement of it |
| `specs/470-builder-throughput/spec.md:21` | (e) the GM's passage of 2026-12-01 on feature size, its row in 467's request.md, or the session's restatement of it |
| `specs/471-measurement-reporting-tools/request.md:4` | (e) the GM's passage of 2026-12-01 on feature size, its row in 467's request.md, or the session's restatement of it |
| `specs/471-measurement-reporting-tools/request.md:9` | (e) the GM's passage of 2026-12-01 on feature size, its row in 467's request.md, or the session's restatement of it |
| `specs/471-measurement-reporting-tools/spec.md:21` | (e) the GM's passage of 2026-12-01 on feature size, its row in 467's request.md, or the session's restatement of it |
| `specs/472-measurement-trials-perf/request.md:4` | (e) the GM's passage of 2026-12-01 on feature size, its row in 467's request.md, or the session's restatement of it |
| `specs/472-measurement-trials-perf/request.md:9` | (e) the GM's passage of 2026-12-01 on feature size, its row in 467's request.md, or the session's restatement of it |
| `specs/472-measurement-trials-perf/spec.md:21` | (e) the GM's passage of 2026-12-01 on feature size, its row in 467's request.md, or the session's restatement of it |
| `specs/473-disk-scratch-hygiene/request.md:4` | (e) the GM's passage of 2026-12-01 on feature size, its row in 467's request.md, or the session's restatement of it |
| `specs/473-disk-scratch-hygiene/request.md:9` | (e) the GM's passage of 2026-12-01 on feature size, its row in 467's request.md, or the session's restatement of it |
| `specs/473-disk-scratch-hygiene/spec.md:21` | (e) the GM's passage of 2026-12-01 on feature size, its row in 467's request.md, or the session's restatement of it |
| `specs/474-docs-small-bugs/request.md:4` | (e) the GM's passage of 2026-12-01 on feature size, its row in 467's request.md, or the session's restatement of it |
| `specs/474-docs-small-bugs/request.md:9` | (e) the GM's passage of 2026-12-01 on feature size, its row in 467's request.md, or the session's restatement of it |
| `specs/474-docs-small-bugs/spec.md:21` | (e) the GM's passage of 2026-12-01 on feature size, its row in 467's request.md, or the session's restatement of it |
| `specs/476-step-11-shakedown/gm-review.jsonl:1` | RN-178 |
| `specs/477-lane-builder-followups/spec.md:123` | RN-180 |
| `specs/477-lane-builder-followups/spec.md:58` | RN-179 |
| `specs/477-lane-builder-followups/spec.md:61` | RN-179 |
| `specs/477-lane-builder-followups/spec.md:63` | RN-179 |
| `specs/477-lane-builder-followups/tasks-done.md:128` | RN-183 |
| `specs/477-lane-builder-followups/tasks-done.md:6` | RN-181 |
| `specs/477-lane-builder-followups/tasks-done.md:71` | RN-182 |
| `specs/478-rust-port-remainder/spec.md:59` | (f) where the notes are kept |
| `specs/478-rust-port-remainder/tasks.md:9` | (f) where the notes are kept |

Left out as (a), the notes' own lines matching the search: docs/process/reviewer-notes.md at
5, 79, 97, 106, 111, 125, 139, 153, 155, 157, 159, 163, 165, 182, 184, 186, 201, 216, 218, 233, 235, 237, 252, 268, 282, 298,
300, 313, 327, 342, 353, 374, 394, 396, 403, 421, 437, 450, 463, 476, 496, 514, 523, 537, 572, 633, 637, 660, 665, 721, 735,
737, 762, 789, 798, 822, 836, 850, 864, 880, 923, 936, 951, 977, 992, 1011, 1039, 1057, 1064, 1070, 1073, 1077, 1088, 1097,
1116, 1120, 1124, 1138, 1142, 1159, 1168, 1172, 1177, 1181, 1186, 1190, 1199, 1204, 1208, 1213, 1217, 1223, 1227, 1236, 1240,
1245, 1249, 1254, 1258, 1263, 1267, 1272, 1276, 1281, 1283, 1287, 1298, 1300, 1303, 1307, 1309, 1316, 1341.

Left out as (b), this feature's own files: `specs/479-process-idents/plan.md` at 1, 11, 27, 33, 47, 108, 140, 148, 169, 237,
314, 517; `specs/479-process-idents/request.md` at 3, 7, 21, 25, 28, 44, 75; `specs/479-process-idents/spec.md` at 1, 31, 38,
67, 92, 97, 243, 312, 320; `specs/479-process-idents/tasks.md` at 1, 17, 29.
Their `request.md`'s amendment 2 is the source of RN-184.

## The completeness counts (one line each)

```
grep -c 'SOURCE: GM NOTES -->$' docs/process/reviewer-notes.md                  # 94
grep -c 'END SOURCE -->$' docs/process/reviewer-notes.md                        # 94
grep -c '^<!-- item: RN-' docs/process/reviewer-notes.md                        # 101 = 94 + 7
jq -r .id docs/process/coverage.jsonl | sort -u | wc -l                         # 184 = 101 + 82 + 1, every id once
jq -r 'select(.status != "UNCOVERED") | .id' docs/process/coverage.jsonl | wc -l   # 0
```
