# `rust/guard/` - writing a guard

These are "Writing a guard" and the guidance the guards' record gave before its guard table, moved out of `docs/process/guards/`
(481 T05; spec FR-009, plan D17) into a part of `rust/guard/CLAUDE.md`, so that they are read by the agent that writes or changes
a guard and not attached to every agent that reads a file under `rust/guard/`. The index, [`../CLAUDE.md`](../CLAUDE.md), is
attached with this part. The lines are the record's own, but for their relative links, rewritten for this `guide/` folder.

**Reading the rows in the develop branch layout** (feature 463, cut over 2026-12-02; [`worktrees.md`](../../../docs/process/worktrees.md)): a row
written before it says "the clone" or "the session's clone" for the coordinating session's tree, now
`/diagram/.worktrees/coordinator`, which the guards resolve from the pool's registry; "a clone's worktrees" for the trees under
`/diagram/.worktrees/`; and "the mirror" or "main's tree" for `/diagram`, the one checkout, at `develop`'s last promotion. A guard's message a
row quotes is quoted as the guard prints it; its words are 463 step 11's. A row's dated record of what happened in a session
clone is history.

<!-- PROCESS: HOOK_SUITES_RUN_BY_CHANGE.suite_on_no_roster_refused -->
**Every guard, gate check and refusal of any kind ships in the same change as its test, and that test runs in the gate** (GM
2026-08-24). `make hooks-test` turns the gate red for a guard with no suite, but only for one whose command stands in
`scripts/hooks/`, is linked in `tests/hooks/` or is named in the target's recipe. Two checks hold the rest (496 T31):

- A new guard module gets its link in `tests/hooks/` (to `guard-shim.sh`) and its suite `test-<guard>.sh`: a test of the guard crate
  (`every_guard_has_its_link_and_its_suite`) refuses a guard of `guards()` with either missing.
- A suite that is written is put on that roster: `make hooks-test` refuses one no name on it runs (`hookrun.sh --orphans`). A test that nothing runs cannot fail: the audit of 2026-08-24 found eight hook
  scripts with eight suites, and nothing that ran any of them.

**A guard's message is terse** (GM 2026-09-26, on a ~1,500-character block message: a line of measurements *"probably just
burns tokens and then distracts from the information that we need to convey"*): what to do instead, and the one fact the
session is missing. Measurements, dates and incident narratives go in the guard's header comment and this file. Trim a
message where its guard's behavior or that message's sense changes, never for a renamed file, and no other message of the guard
(S1282). Finding what misfires: `make audit` and `make guard-log GUARD=<name>` for
firings; hook timeouts and crashes are not in the guard log, so `grep -rhoE` the transcripts under
`~/.claude/projects/*/*.jsonl` (a Python read of the ~12 GB times out).

<!-- PROCESS: GUARD_EDIT_STATES_REASON.reason_stated -->
**A hook entry's command is short too** (feature 451 T169, the GM 2026-11-23: *"could we accomplish the same thing with no loss
of fidelity and fewer tokens?"*): the harness prints an entry's command with every block or notice it emits, and the old
239-330 character commands were 1.66M characters of one session's transcript (6,665 stored occurrences, measured 2026-11-23). Each
entry of `.claude/settings.json` is `"$CLAUDE_PROJECT_DIR"/scripts/hooks/l7r-hook <event>` (or `setup`), within 64 characters
(a knob, GUESS) by `tests/hooks/test-l7r-guard.sh`; the mirror-or-tree choice, the timeouts' reason and the setup hook's why
live in the launcher's header. A settings edit takes `make guard-edit FILE=.claude/settings.json WHY="<reason>"`, never an
escape marker in a command every hook message repeats.


## Writing a guard

**A PROGRAM IS READ BY ITS NAME, HOWEVER IT IS SPELLED, BY ONE READER, AND WHAT IT CANNOT READ IS A LIMIT ACCEPTED** (451 T295,
T306). `rust/guard/shared/text/src/spelled.rs` names a command's program by its word's last path part, past a `\`, its quotes, its
`VAR=` words and its wrappers with their options - `xargs` among them since T306, past `-I {}`, `-n 50` and the rest (`xargs -0
git add --` ran five times in the week to 2026-11-27 and was a write no reader saw); a guard that asks "is this git" asks it there.
What no guard reads, each accepted as a limit with its count over the 71,565 Bash calls of 2026-11-20 to 11-27 (the session
transcripts; the event logs keep no command text): a name the shell builds (`$GIT`, `g\it`, `$(which git)`), 0 uses - reading it
means running the shell; and a program a shell runs from its `-c` string (`sh -c 'git ...'`), 1 use, a probe under `/tmp`, for the
walk's guards (make-only, no-poll and readme read the string themselves). The walk would have to unquote the string it blanks, read
`-c` among bundled options, walk it where the shell stands and give its writes a segment no guard finds in the command (451 T453's
section). Since 451 T453 the rest read `spelled` too: a quoted `"git"` at the history guard, and claims-file's git exemption,
`rust/maps/shared/src/parked.rs`'s `git mv`, phase-source's readers, house-style's held `$(git grep ...)` and shell-check's `is_git_commit` -
which also read `git -C <dir> commit` as no commit, 456 real calls in the week, their `-m` messages never judged.

<!-- PROCESS: TESTS_DECIDE_ON_VALUES.no_process_started -->
<!-- PROCESS: TESTS_DECIDE_ON_VALUES.unknown_git_stops_test -->
<!-- PROCESS: TESTS_DECIDE_ON_VALUES.real_git_tests_kept_few -->
**A GUARD'S TEST STARTS NO PROCESS** (491 T58): a fixture that wants a repository calls `l7r_os::testkit::git::run(<dir>, &["init"])`
and the rest with git's own words, and every `git` the guard then asks through `l7r_os::tool` is answered from memory; a gate
launcher is stood in for by `testkit::launcher(<script>, |words| testkit::says(<exit>, <out>))`. A command or option the in-memory
git does not know stops the test: add it in `rust/guard/shared/held_git/` with its line in its `src/tests/e2e.rs`, `e2e/picks.rs`, `e2e/pool.rs` or `e2e/store.rs`,
which hold both gits to one answer. A test of the real git stands in its module's `tests/e2e.rs`.
`testkit::held_linked_worktree` is a clone and its linked tree held so, and `git::dated(<seconds>, ..)` dates the commits made in it.

<!-- PROCESS: GUARD_MESSAGE_TERSE.budget_by_kind -->
<!-- PROCESS: GUARD_MESSAGE_TERSE.list_capped -->
**A MESSAGE COSTS ITS READER EVERY CHARACTER, SO EACH IS HELD TO A BUDGET AND REVIEWED** (feature 451 T170; the GM 2026-11-23,
451's request.md "on hook output length": *"could we accomplish the same thing with no loss of fidelity and fewer tokens? ...
Maybe even something mechanically enforced"*). A per-hook comment giving its word count and its reviewer was the GM's sketch; a
comment drifts from the text it describes, so the TEXT is read instead. Every refusal, block and notice a guard suite renders is
kept (`protocol::keep`, under `tests/hooks/hookrun.sh`, in `<git dir>/hooks-test/messages/`), and `make hooks-test` ends with
`l7r-guard messages check` (`rust/guard/src/suite_tools/messages.rs`): each wording - the text with its paths, ids and numbers
masked, keyed by a SHA-256 of guard, kind and wording - must be within its kind's budget (a notice 900 characters, a refusal or
block 1,800, both a GUESS set from the longest of the 279 wordings measured after T170's cuts, its plan section) and have a verdict in `.tooling/logs/guard-messages.tsv`:
`PASS` from the `message-check` agent, or `BASELINE` (stood before T170, unreviewed; or a wording sessions already read that a
suite renders newly, whose review would not repay itself - T177's break-even, 31,680 characters a key - recorded with its measured
figure, `make guard-messages KEY=<key> VERDICT=BASELINE BY="<its characters a session>"`, 451 T174). A wording whose
only change is a name or a path carries the verdict of the one it replaces, with no review (S1282; the command:
`docs/process/GUARD_MESSAGE_TERSE/CLAUDE.md`). A new or changed wording fails it (never a builder's `SUITE=` run, which only names it, S2277),
printing the message, its length, its budget and the fix: `make guard-messages BUNDLE=1`, one `message-check` dispatch on the bundle,
`make guard-messages KEY=<key> VERDICT=PASS BY="<agent id>"` (past the budget, only with `OVER="<why every word is needed>"`
from the check). Writing one: say what was refused or done and what to do; keep the fix command and the escape in full the first
time; a list growing with its input shows `l7r_base::listed::SHOWN` items (2; 1 in blocked-fetch's notice),
then `and N more:` with the command that prints them all (or the `cat` of a kept file), each item whole, by calling
`l7r_base::listed` - whole where the cap saves nothing, the file cannot be written, or the list is its fix command's argument;
a command run by hand prints every item; a repeat unchanged is one line
(`l7r_base::once`); the history behind a rule goes in the code's comment, not the reader's message; a word the message only names
(a spelling it corrected) goes in a code span, since the record keeps the text and the push's house-style delta check reads it.

<!-- PROCESS: GUARD_MESSAGE_TERSE.review_owed -->
**A builder runs a changed guard's suite once, its code and words final** (470 T09): `make guard-messages SUITE=<guard>`. A message added or
changed gets a suite case that renders it, or nothing holds it. A wording named as new is no red and is reviewed at validation (S2277): a
builder dispatches no `message-check` and records no verdict.

**What a guard costs is what its caller waits** (the GM, 2026-12-23, RN-243): a hook holds up every call it matches, so its time is all
waited on; what it starts in the background runs beside the work. Where a guard's reason or audit entry states time - what it costs or
what it saves - it says which of the two each figure is, or that it was not measured, and never adds them.

**A GUARD THAT CAN PRODUCE THE COMPLIANT COMMAND SHOULD PRODUCE IT** (GM 2026-08-30: *"are there
places where a makefile command is refusing to do something but a tool could do a rewrite or return
additional context or whatever?"*). A `PreToolUse` hook may return `updatedInput` - the command
REWRITTEN - and `additionalContext` - a line the model reads - both at exit 0 and both costing
nothing, while exit code 2 costs a model round trip. The ladder:

- **REWRITE** where the guard already names the compliant command in its own refusal (`make-only`,
  `no-poll`, `pair`, `house-style`, `main-tree`, `clone-sync`'s stale head). Never guess: a shape the
  matcher cannot rebuild exactly keeps the refusal, because a wrong rewrite costs a session its
  command while a refusal costs one turn.
- **TEACH FIRST, FREE** where a block cannot be avoided but the lesson can arrive earlier
  (`guard-file` at Read time, `batching` one turn below its bar, `measure` on the first run).
- **STAY A REFUSAL** where the action is destructive or irreversible, or the refusal IS the content:
  `repo-safety`, `source-block`, `readme`, `discard`, `clone-sync`'s name-routing and live-claim,
  `no-branch`, and the blocks inside `measure` and `gate`. `F164/research.md`
  R3 records why for each, and R6 does the same for the Makefile's own refusals - nearly all ask for
  a DECISION (a written reason, an authorization at a terminal, a procedure), which no substitution
  can supply.

**Do the right thing and say so** (GM 2026-09-07: *"anytime we are able to say that a command was run
incorrectly and then supply the correct thing to do, then it is at least possible that what we should
do is simply do the correct thing and then inform the session through hook context that we have done
it"*). The verdict is made PER REFUSAL BRANCH rather than per guard, because a guard-level verdict
converts one branch and leaves the rest unexamined:
`F212/research.md` R1 classifies every branch. Of the corpus
`tests/hooks/fixtures/guard-refusals-2026-09.json`, the 97 `make-only` rows alone are held to their recorded verdicts
(`rust/guard/src/guards/case_tables.rs`, `the_make_only_rows_of_the_refusal_corpus_keep_their_verdicts`); nothing asks the verdicts
of the `no-poll`, `pair` and `clone-sync` rows, whose guards are held by their own suites.
What stays refused, and why: `make-only`'s `guard-write` and `guard-file`'s no-marker (the compliant
form is an Edit carrying a REASON, which only the session has), `batching` (the fix is to make fewer
turns, which no rewrite of one command can do), and the destructive or decision-shaped refusals
above.

<!-- PROCESS: GUARD_ESCAPE_STATES_REASON.used_not_mentioned -->
<!-- PROCESS: GUARD_ESCAPE_STATES_REASON.prompt_excepted -->
**An escape is an invocation too.** Every guard's BLOCKING decision is anchored through
[`rust/guard/shared/base/src/escape.rs`](../shared/base/src/escape.rs), and every token matched in a COMMAND goes through
`l7r_base::escape::used` (`hm_escape.py escape <TOKEN>` until feature 449 T129), which blanks heredocs and quoted strings, drops what
a search looks for (`escape/search.rs`: whatever keyword, wrapper or bracket leads it, 523 T63) and drops `for VAR in` word lists, matches the token by its whole name and reads the reason where it is used; that file's own tests
hold it (`a_mention_is_not_an_escape`, `a_searcher_s_leading_assignment_is_an_escape`, `the_reason_is_read_where_the_token_is_used`). NOTHING CHECKS THAT EVERY TOKEN GOES THROUGH IT. That a file which
reads a token records it, the scan `escape-records` asks at validation: record it under the token's own rule (`GATE_OK` as `gate-ok`), or say where
the record is in a comment directly above the code: `// ESCAPE RECORDED HERE: <TOKEN>` over a record whose rule has another name,
`// ESCAPE RECORDED ELSEWHERE: <TOKEN>` over the reading where another file records it, both with ` as <label>` where several do (`rust/gate/crates/checks/src/checks/documents/escape_records.rs`). A second
branch of one file it does not see. So the author of a new escape holds the rest by hand: decide a command's
token by `escape::escape_or_refuse` or `escape::used`, never by `contains`; log the escape with its reason; and give the guard's
own tests one case of the token used (let through and recorded, as `an_escape_is_recorded_with_its_reason` in
`rust/guard/command_rules/src/guards/make_only_hooks/tests.rs`) and one of it only mentioned (still refused). Why it matters: the
escape RATE is the statistic this project acts on, and `measure` clears its counter and `gate` removes its state file on the escape
branch, so a session grepping for a token to learn how the escape works would otherwise switch the guard off for its next command.
The one deliberate exclusion, stated at the point of change: an AGENT'S PROMPT (`pair`'s and `escalation`'s branches), because a
prompt is prose with no command grammar.

**When you add a guard**, three properties, each learned by getting it wrong: match INVOCATIONS not
mentions (seven false positives in one feature - a grep, a commit message, a docstring, a fixture
argument, a redirect, a test harness, and a hook that blocked its own repair); check the ESCAPE FIRST
or the guard cannot be repaired through the channel it guards; and prove it FIRES by deleting it and
watching a test go red.

- **To match an invocation**: anchor to a command's position, ask for the operator beside its target, and read calls from the syntax,
  never by searching the text. The shared readers do it (`rust/guard/shared/text/src/shape.rs`, `spelled.rs`); use them.
- **The test goes both ways**: the guard fires on the case it is for, and stays quiet on correct work. The second half protects the
  project, since a guard that fires on correct work teaches a session that the escape is part of the routine.
- **The case that fooled a guard goes into its table of cases**, so that it cannot fool it again.


**Deliberately NOT enforced**, because a guard that fires on correct work teaches a session to bypass
every guard: the caste sense of "people" (correct in narrative and vow voice), gender-neutral
office-holders (named characters keep their pronouns), the kanji triangle (`docs/process/MAP_LABEL_WORDS/`),
and the rules of conduct: research before a guess (`docs/process/RESEARCH_BEFORE_GUESS/`), a defect
fixed where it is found (`docs/process/feature-work/part-2.md`) and a run carried to its end unattended
(`docs/process/feature-work/part-1.md`).
