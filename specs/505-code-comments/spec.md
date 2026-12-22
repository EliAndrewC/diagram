# Feature 505: the comments in the Rust code, gone through file by file

**Feature Branch**: none (main, in the coordinator's tree)

**Created**: 2026-12-22

**Status**: Open

**Affects**: tooling

**Approved**: the GM, 2026-12-22, "And yes, please file this as its own feature, starting with that trial."

**Input**: `request.md`, whole: his two messages of 2026-12-22 (about 11:30 and 11:42 AM Eastern), dictated by voice, and the
session's own summary of the sample and the draft standard he was shown between them; and his go-ahead of about 2:35 PM. What is his is quoted here; a choice of ours is
marked CHOICE.

## Why

The GM, 2026-12-22: "go through our comments for, for all of our Rust code, like literally all of it, just going file by file, and
then in every case, kind of looking at every module-level comment and function-level comment, and then kind of asking whether or not
the comment deserves to be there. Is it well-written? Is it saying why something exists and not just documenting what is happening?"

The session's sample (`request.md`, "The session's sample and the draft standard he was
shown between the two"): over 3,642 Rust files outside `rust/parked/`, 26,621 of 107,822 comment lines
name a task, a date or the GM, and 411 of 1,906 files outside the tests are more than half comment. In the five files read, few
comments restate the code and most give a reason; what they hold too much of is history. The work is therefore mostly cutting history
away from reasons without losing the reasons.

## The standard

A comment says why something exists or what would surprise its next reader: "what is somebody reading this comment in the future going
to need to see?" Each rule below names what it rests on: HIS WORDS (a quotation), DRAFT (one of the five draft rules he was shown
before he approved the filing) or CHOICE (ours, where both leave the case open).

### What a comment is for

- **S1. Why, not what.** A comment says why the thing exists, what it is trying to accomplish, or what would surprise a reader. (HIS
  WORDS: "a function that explains why we are doing things or, like, what is this function trying to accomplish"; DRAFT 1.)
- **S2. Implementation details only where they surprise.** They stay where they "are counterintuitive, if we are doing something for
  performance that we otherwise would not do, or whatever". (HIS WORDS.)
- **S3. Never a restatement** of the code or of the function's name. (HIS WORDS: "completely worthless", since it can only "fall out of
  sync with what the code is doing"; DRAFT 4.)
- **S16. Well written.** A comment that is kept is clear and plain to a reader who was not there when the code was written: whole
  sentences, no shorthand of ours left unexplained, no more words than the reason needs. (HIS WORDS: "Is it well-written?"; what that
  asks of a sentence is CHOICE.)

### What a comment does not hold

- **S4. No history.** No number or date that tells how the code came to be - a task or feature number, a day, a commit, a batch or a
  run - and no account of what the code used to do. (DRAFT 2.) CHOICE: a number or date that is not the code's history stays, such as an
  example of a format the code parses (`` `489 T16` `` in `rust/gate/crates/plan/src/plan/lint/deferral.rs`).
- **S5. No account of code removed or moved.** (HIS WORDS: "I deleted some code from this spot during a refactor".)
- **S6. An old bug is its lesson, in one sentence.** Where a past failure explains the code, the comment says what goes wrong without
  it; the story is in the process decision or in git's history. (DRAFT 3.)
- **S7. No person's name.** (HIS WORDS: "Leaving people's names in comments, which we generally prefer to avoid doing.") CHOICE: "the
  GM" counts as a name where a comment credits him, quotes him or dates his words; the rule he set is stated as a rule. Where he is what
  the code is about - his queue, a message to him, his words in a `request.md` - the comment names him. CHOICE: an author's name that is
  part of a source's title or citation stays.
- **S8. No pointer to what will not last.** Nothing that is not in git, and nothing that goes stale in place: a plan's or spec's
  decision or section number, a scratch path, a transcript, a log of the lane or of a session. (HIS WORDS: "Reference to transient
  plan files", his example a section number of "a file which is never checked into source control".) CHOICE: our plans are in git, but
  their numbering is a feature's working paper, so a pointer to a plan's number goes too; the reason it stood for is written instead.
- **S9. No path that holds only on one machine or in one worktree.** (HIS WORDS: "whatever file path they happen to occupy on the
  developer's workstation".) A file of this repository is named by its path from the repository's root. CHOICE: a path outside the
  repository that the code itself opens or defaults to may be named in the comment on that code, since it says what the code does.
- **S10. No dismissal without its reason.** An ignored error or a skipped case says why it is safe to ignore. (HIS WORDS: "several
  errors were ignored with a comment which simply read // we don't care about this and no other explanation.")
- **S11. A comment on a setting says what the setting does.** (HIS WORDS: "Config options which straightforwardly do something
  different from what their comments say they do.") CHOICE: the same holds for every comment, on a setting or not: one that does not
  match its code is a fault, handled by FR-009.

### What always survives

- **S12. The process and research citations stay.** (DRAFT 5.) A `Research:` claim line is left word for word, the GM named in one
  included, since checks read its text. Of a `PROCESS:` line, the marker and its idents, or its `GUESS` or `NONE`, are left exactly as
  they are, and any words after them are held to this standard like the rest of a comment. An `Asserts` line stays word for word: it ties
  a test to a process decision's rule.
- **S13. A comment that a check or tool reads stays**, by the table below.
- **S14. A reason is never just dropped.** The reason behind counterintuitive or performance-driven code stays with the code. A reason
  found only in a comment, where S4 to S8 take the comment out, either moves to the process decision it belongs to, which the code
  cites, or stays in the code as one sentence. CHOICE: where the writer and the reader (FR-006) are not agreed whether something is a
  reason, it stays as one sentence.
- **S15. A number's ground stays, its date does not.** CHOICE: a comment on a setting keeps what the value rests on in a sentence ("the
  slowest honest run took 28 minutes") or says it is a guess; the dated measurement goes to the process decision that holds the value,
  if it is not there already.

### The markers that code reads

Found on 2026-12-22 by this search, run in the repository's root, and by reading what it named. Its first two patterns find code that
looks at comment lines, whatever word it looks for; the rest find the marker words themselves:

```
git grep -nE '"//|comment_form::|CANON\\b|"Asserts |["A](PROCESS|Research):|_OK:?"|"(usage_log|log usage)"' -- rust/gate rust/guard scripts tests/tooling Makefile ':!*tests.rs' ':!*/tests/*'
```

A marker that a batch finds read by code and missing here is added to the table before the comment is touched.

| Marker in a comment | Read by | So |
|---|---|---|
| `PROCESS: <IDENT>`, `PROCESS: GUESS`, `PROCESS: NONE` | `rust/gate/crates/claims/src/claims/process/cite.rs`, for the checks in `rust/gate/crates/process_checks/src/checks/process_idents/` (`settings.rs`, `exits.rs`) | stays, in its place: directly above its item, or in the file's opening comment |
| `Asserts <IDENT>.<rule>` | `rust/gate/crates/core/src/ident_scope.rs`; `rust/gate/crates/process_checks/src/checks/process_idents/tested.rs` | stays, opening its line |
| `Research:` and its claim lines (`<label> - <backing>`), the backing `GUESS`, `UNRESEARCHED`, `CONVENTION`, `DEVIATION`, `CANON`, `NONE` or a question file | `rust/gate/crates/claims/src/claims/grammar.rs` and `rust/gate/crates/claims/src/claims/units.rs`; a `CANON` line also by `rust/gate/crates/checks/src/checks/gm_attributions.rs`, which asks it to name the record of the GM's words | stays word for word |
| `FILE_SIZE_OK:` in a file's first 40 lines | `rust/gate/crates/checks/src/checks/file_scale.rs` | stays, within those lines |
| `CONFLICT_MARKERS_OK:` in a file's first 40 lines | `rust/guard/shared/hooks/src/guards/conflict_marker_hooks.rs` | stays, within those lines |
| `// ONE STEP: <reason>` directly above a function | `rust/gate/crates/rustc/src/rustc/fn_length.rs`, its word in `fn_length/split.rs` | stays; none stood on 2026-12-22 |
| `FR-008's one end-to-end test (ask:449-T167-realtree):` above a test | `rust/gate/crates/rustc/src/rustc/times.rs` | stays word for word |
| the words `usage_log` or `log usage` anywhere in a file under `rust/gate/` or `rust/guard/` that is no test | `rust/gate/crates/checks/src/checks/tool_signals.rs`, which passes over a file holding neither and then refuses a registered tool that no code records | one of the two stays in the file; about 35 files hold them in a comment alone (`file_scale.rs` one), and the sentence around them is held to the standard |
| `GUARD_EDIT_OK:` | `rust/guard/command_rules/src/guards/guard_file_hooks.rs`, in the text of the edit being made: anywhere in its new text for a guard file, and for the root `Makefile` refused where the edit adds one | goes (CHOICE, below) |

CHOICE: a standing `GUARD_EDIT_OK:` comment is history under S4. It gave the reason for one edit, to the check of that edit, and git
keeps it; no code needs it to stand afterward. About 1,500 comments of the Rust code open with one (counted 2026-12-22, method: a search
of the `.rs` files outside `rust/parked/`). The process decision `GUARD_EDIT_STATES_REASON` already refuses the marker in the root
`Makefile` because it "is a comment that outlives its edit". Each is taken out under S14, a reason in it for the code kept as a sentence,
and the edits of guard files made here give their reason through `make guard-edit`, which leaves no comment.

`SAFETY:` above an `unsafe` block is read by no code here (the lint that asks for it is not turned on). CHOICE: it stays, as the reason
the block is sound and Rust's own convention. The other `..._OK` words the guards know are read in a command, not in a comment.

## User Scenarios

### User Story 1 - the GM judges the standard on real files (Priority: P1)

The GM sees four files of our own code before and after, and says whether that is what he wants before the rest is done.

**Why this priority**: he asked for it first ("starting with that trial"), and a standard judged on examples is cheaper to change than
one applied to thousands of files.

**Independent Test**: the four files are rewritten and landed, and their before and after are ready for the GM, with nothing else of the feature built.

**Acceptance Scenarios**:

1. **Given** `rust/gate/crates/lane_watch/src/wake.rs`, whose opening comment is 78 lines (counted 2026-12-22, method: its lines before
   the first that is no comment), mostly of incidents, **When** the trial is done, **Then** its comments follow the standard, and each
   reason they gave is in the code or in a named process decision.
2. **Given** the trial's files, **When** the GM is shown them, **Then** he sees comments as they were and as they are, what was removed,
   and where each reason that left the code now stands.
3. **Given** the GM changes a rule on seeing them, **When** Phase 2 starts, **Then** this standard says the changed rule and the
   trial's files follow it.

### User Story 2 - someone opens any Rust file and reads why (Priority: P2)

A session or the GM opens any Rust file of ours and finds comments that tell them what they need and nothing about how the file came to be.

**Why this priority**: it is the feature's purpose, and it waits on the trial.

**Independent Test**: any one crate, finished, is counted by FR-010 and read against the standard, whether or not another is done.

**Acceptance Scenarios**:

1. **Given** a batch that has landed, **When** the comment lines of its files are counted, **Then** each one the count still finds is on the
   batch's list with the rule that lets it stand.
2. **Given** the same batch, **When** its code is compared with its comments taken out, before and after, **Then** the two are the same.
3. **Given** a comment that gave the only reason for a counterintuitive line, **When** its batch lands, **Then** that reason is still in
   the code or in the process decision the code cites.

### Edge Cases

- **A dismissal whose reason cannot be found** in the code, its history or a process decision: no reason is invented. The ignored error
  is filed under FR-009 as a possible bug, and the comment stays until that task settles it (CHOICE).
- **A file changed by other work while its batch is under way**: the batch answers for the comments that stood when it was taken up; one
  written since is not its fault, nor is it counted against it (CHOICE).
- **A file whose comments are all sound**: it is left alone, and the batch says it was read.
- **A process decision that already holds the reason**: the comment cites it, and nothing is written twice.
- **No process decision fits a reason**: it stays in the code as one sentence. No decision is created only to hold a comment.

## Requirements

### The scope

- **FR-001**: Every comment in every `.rs` file of the repository is read against the standard, and kept, rewritten or removed; module,
  function and line comments alike, the tests' included. ("literally all of it, just going file by file".) `rust/parked/` and the test
  fixture `tests/fixtures/rust/fixture/src/lib.rs` are in it. One exception: the scripts saved under `docs/records/measurements/`, which
  are records of what was run, their dates and task numbers the content they are kept for.
- **FR-002**: Only comments change in a `.rs` file. The code, its string literals and its attributes stay as they are. The documents that
  receive a reason under S14 change too. ("we don't need to change anything about the Rust code itself".)
- **FR-003**: No comment is added where none stood, but for the reason S10 asks and the sentence S14 keeps. CHOICE: he asked whether each
  comment that stands deserves its place, not for new ones.

### The order

- **FR-004**: Phase 1, the trial, starts at once: `wake.rs` and three ordinary files. CHOICE: the three are drawn from the session's
  random sample - `rust/gate/crates/land_carry/src/carry/taken/follow.rs` (an incident told at length),
  `rust/gate/crates/measure_lane/src/measure/tool_builds/leftover.rs` (a report's explanation) and
  `rust/guard/shared/hooks/src/guards/house_style_hooks.rs` (a guard, dense with process citations).
- **FR-005**: The trial's before and after are made ready for the GM, by scenario 2 of User Story 1, and Phase 2 starts once he has said to go on. A
  rule he changes is changed in this spec first. He answered on 2026-12-22 without seeing the examples: "If the comments trial is finished
  and seems to read well, then go ahead and just proceed with the rest of the rollout. I don't need to do any further review myself." So the
  session read examples 1 to 9 and the agent amending the plan 10 to 13; both judged that they read well, and he changed no rule. CHOICE: what is
  made ready is a chosen set of comments from each file, good and hard cases
  both, with the whole files at hand, not every line in the message.
- **FR-006**: Every batch, the trial included (CHOICE for the trial), is read by an adversarial reader who did not write it, with the old
  comments, the new ones and the code in front of them. The reader looks for three things: a reason that was lost, a comment that does
  not match its code, and a comment that is not clear and plain (S16). Each finding is mended, or answered - a lost reason with the
  place it now stands - before the batch is handed in.
- **FR-007**: Phase 2 goes a crate at a time, so that each crate is recompiled on `staging` for it as few times as its batches allow. CHOICE:
  each batch lands by itself, also where a crate too large for one batch is split into several; small crates may share a batch; and
  `rust/parked/` is filed last. (Amended after the trial, which showed that most crates may be several batches: before, a split crate's
  landed together, which would now hold them off `staging` for hours. The coordinating session's choice, within the GM's "I'll let you just
  handle that".) CHOICE: nine batches of three sizes are filed first, and the rest from what those nine cost. Nothing compiles the parked
  stages, but `gm_attributions.rs` reads their `CANON` lines; and rewriting their comments resumes none of them, which stays the GM's to
  decide.
- **FR-008**: The batches are documentation tasks, built in the light trees, which compile nothing. ("I think it can be entirely
  documentation tasks".)

### What is noticed on the way

- **FR-009**: A bug that is noticed is filed as a task of its own and not mended here, and nobody hunts for one. ("even if we're not, like,
  looking for them".) Where a comment and its code do not agree and the code is right, the comment is corrected; where the code looks
  wrong, the task is filed and the sentence that disagrees stays until that task settles it (CHOICE).

### The count

- **FR-010**: Each batch states, before and after, how many of its comment lines hold something the count can see: a task or feature
  number, a date, a commit, the GM named, a plan's decision number, a home or scratch path, a standing `GUARD_EDIT_OK:`. The count cannot
  tell a break from a line the standard allows, so each counted line left standing is listed with the rule that allows it: S4 (an
  example), S7 (the GM as the code's subject), S9 (a path the code opens), S12, S13 or FR-009. CHOICE: the count is a measurement run
  for this feature, and refuses nothing.

## Success Criteria

- **SC-001** (FR-004, FR-005): The trial was finished, its examples (`trial-examples.md`) were ready for the GM and were read for him
  and judged to read well, his words of 2:35 PM asking for no review by him; and Phase 2 began only after he said to go on.
- **SC-002** (FR-009): In every file of FR-001, as its batch lands, every comment line FR-010 still counts is on the batch's list with the rule
  that allows it, and no line is left that no rule allows. The sample's 26,621 lines are where the count starts, `rust/parked/` and the
  test fixture to be added to it.
- **SC-003** (FR-003): Every batch has a reader's report by someone who did not write it, and no finding of FR-006's three kinds is left open.
- **SC-004** (FR-002, FR-008): Every batch's `.rs` files are the same before and after once their comments are taken out.
- **SC-005** (FR-002): Every marker the table keeps stands after a batch as it stood before, and the checks that read them pass.
- **SC-006** (FR-007): Every file of FR-001 is named by one batch as read.

The size of the comments is no criterion, and no saving of tokens is estimated: "I'm not asking you to, like, estimate future token
savings or whatever."

## Out of scope

- Standing checks on comments: lint rules, a reader for each edited function, a process decision on how comments are written. The GM:
  "we should probably pass off this message to the process reviewer notes to consider later"; they are the process reviewer's note
  RN-236 (`docs/process/reviewer-notes/part-19.md`). Until then a comment written by other work may bring a fault back, and this feature
  does not answer for it.
- Comments in scripts, the `Makefile` and `Cargo.toml` files, and the crates' `CLAUDE.md` files: he asked about the Rust code.
- Changes of the code, renaming included, that would make a comment unneeded.

## Assumptions

- Git's history keeps every comment removed, so S4 to S6 lose no record, only its place in the file.
- The standard lives in this spec while the feature runs; what becomes of it afterward is RN-236's.

## Review history

- 2026-12-22, round 1: CHANGES REQUIRED, 6 items (parked and the fixture in scope; a well-written rule; the marker search and rows;
  words after a `PROCESS:` line; what the count allows; `wake.rs` measured), applied.
- 2026-12-22, round 2: FAITHFUL.
- 2026-12-22, round 3, on the amendment after the trial (FR-005, FR-007, SC-001): CHANGES REQUIRED, 4 items (his condition and who read the
  examples; the showing he waived; User Story 2's scenario 1 for a split crate; a section's name), applied.
