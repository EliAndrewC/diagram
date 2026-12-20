# Where the process reviewer's notes are kept, and how the coverage ledger's items were counted (479 T02) - part 1 of 3

Part 1 of [coverage-sources.md](../coverage-sources.md), which lists every part; split by its own headings within the 20,000-byte bar (484 T34).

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
| RN-118 | `rust/gate/crates/task_add/src/task_add/fold.rs` | named in D2: when to require or default to folding is the reviewer's question |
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
