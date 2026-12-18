# The process-decision conversion procedure

Load this file when: your task line carries `[procedure: process-decision-conversion]` (you convert, rewrite or change one
process decision's directory, `docs/process/<IDENT>/`, into the format `docs/process/process-format.md` sets), or you are the
session closing such a task.

Feature 485 T01 (spec US2 scenarios 1-3, FR-005, FR-006; plan D2, D4, D6, D7, D9). The three parts below are read by
`l7r_shared::procedure` (485 T02): the `## ` headings in this order, the `replaces:` line under the first, a checklist step a
list line and its pitfall a nested line under it. A task of this kind skips the plan section, its Approach block, `make decide`
and the plan review; the close-out below is what replaces the plan review's judgment and the default's close (spec US1
scenarios 4 and 5). The lane's mechanical checks (`make quick`, the batch gate) stand as for every task. The figures are 483
T33's trial (`NO_POLLING`, 2026-12-12, 50.5 min of wall clock; `specs/485-task-procedures-by-kind/request.md`, the measurement).

<!-- PROCESS: GUESS -->

## Opening check

replaces: plan review

Run by `make builder-brief` before it takes the pool tree, so before any edit (plan D4, 485 T03); a refusal names the task and
the default, re-filing it without the tag, with no escape.

- The task line names exactly one ident in backticks, and `docs/process/<IDENT>/` is a directory at the tree's base.
- Each path of the queue entry's `files=` is under that directory, a file citing `PROCESS: <IDENT>` or its test file (485
  T169; comment lines alone change), or the feature's own `specs/<feature>/` files, written by the conversion's records.
  - A change reaching past the directory and the comment lines citing it (a guard's behavior, a check's code) is not of this
    kind: it runs the default, or is split into a conversion task and a default task (spec US2 scenario 5). A diff that grows
    past the declared scope later is refused at the close-out's record (`make procedure-close`, plan D6).
  - `make task-add PROCEDURE=process-decision-conversion` writes that queue entry when it files the task (485 T18): `files=`
    the ident's directory, each tracked file a `git grep` finds citing it and their tests; filed outside the coordinator's
    tree, it prints the `make queue-add` to run there; its `FILES="-<path> +<path>"` mends a wrong scope before the brief.
- Before the first edit the builder reads `docs/process/process-format.md` whole: its checked rules, judged rules, stopping
  rule, source notes and capture rules.

Before the brief, the session's (485 T32): a citation run (the working checklist's site list and citations, 485 T23) on a
decision that has passed no `process-format` run since its conversion first runs `process-format` once on its directory, as the
close-out does, its BROKEN findings fixed by a fix round, and the citation task is briefed after; the close-out's runs then
judge the citations, not the earlier conversion's text. Pitfall: 485 T24's first close-out run found 7 BROKEN, all in the
earlier conversion's text, not the citations (`docs/records/measurements/2026-12-15/citation-trials/GATE_PREFLIGHT_FIRST.md`).
`make builder-brief` holds it (485 T44): a task's first brief on an ident already in the new layout is refused until the run's
passing reply, or the round arbiter's ruling on the format trigger, is saved as `<IDENT>-verdict.md` beside its bundle under
`<git common dir>/l7r-process-format/<run>/`; the refusal names the run. Pitfall: 485 T39's brief passed `COORDINATOR_KEPT_AWAKE`
with no bundle ever written for it, so its close-out judged the old text with the citations (T42).

## Working checklist

- Read each source once, and write the source notes as you go: `<git common dir>/l7r-handoffs/<feature>-<task>-sources.md`
  (process-format.md's `source_notes`; 477 T410), a bullet a source - the commit, the feature and task with its spec, plan or
  research item, the ruling, the file - with its path and line, and the reasons and figures taken from it into which file of the
  directory. It is outside the tree and in no diff; `make builder-brief` names it in the task's later briefs, and a fix round
  reads it first, rereading a source only for what it lacks and adding what it read.
  - Pitfall: reading sources took 15.0 of the trial's 50.5 min (30%), and its fix round 1 reread every source the conversion
    had read, 6 of its 14.7 min (477 T410's line).
- Run the cheap checks first: `make process-refs IDENT=<IDENT>` after each edit to the directory (`refs_generated` is checked),
  then `make quick`, which runs its text, size and ident checks first (`check house-style-delta`, `check md-size`, `check
  process-idents`) and the engine build last, so a red on them comes back in seconds (477 T409). Where a citing comment in a
  crate changed, `make builder-checks CRATE="<that crate>"` after.
  <!-- PROCESS: GATE_PREFLIGHT_FIRST.quick_engine_last -->
  - Pitfall: `make quick` went red on cheap text checks (`escapes_backticked`, md-size) after about 100 s, twice in the
    trial's conversion and once in its fix round 1 (477 T409's line); make quick, process-refs and builder-checks took 8.6
    of its minutes (17%).
- Take every reason from the source it names - the feature and task's line, the ruling, the GM's words by feature and task -
  and write it from that text open beside you, never restated from memory (process-format.md's `reasons_sourced`); where no
  source gives a boundary's reason, `why.md` says it is unexplained (`scope_and_reason`).
  - Pitfall: the pilot's quiz answered its Q9 confidently wrong from a reason restated from memory (process-format.md, "The
    capture rules").
- List every SITE of the decision's rules and cite each (485 T23; the GM 2026-12-13, `specs/486-one-writer-one-home/request.md`
  lines 38-82: "find all of the places where a process decision is referenced and add rule references as well"). A site is code
  that enforces or decides a rule, or a doc that instructs - an agent file, the builder rules, a skill, a procedure; a
  descriptive doc, a test and a spec are no site (the GM: "tests and specs should be excluded"). Search by the ident, by each
  rule's own words and by the commands and paths the decision names, never by the ident alone, and write the list into the
  source notes, each site with its path and line, the rule it carries and whether it was cited before. A site that lacks one
  gets its citation in a comment, the bare `PROCESS: <IDENT>[.<rule>]` (`//` in `.rs`, `#` in a shell, Makefile, Python,
  TOML or YAML file, `<!--` in `.md`), its comment lines alone changed; the file then cites the ident, so the close-out's scope
  holds it. `PROCESS:` opens the comment (`# PROCESS:`, `/// PROCESS:`), one rule a line, and no summary follows it (485 T54,
  the GM 2026-12-15: "it's the wrong level of detail"): `check process-idents` (`summary.rs`) refuses a citation carrying its
  ident's summary, `make process-cite` strips every copy, and `make process-rule RULES="<IDENT>.<rule>"` prints what a bare
  citation names.
  - Pitfall: a comment with words before `PROCESS:` is no citation (`cite.rs` reads the marker, then `PROCESS:`): 485 T24 found
    the two rule citations `GATE_PREFLIGHT_FIRST` had, `(477 T409; PROCESS: ...)` in the Makefile and `derived_quick.rs`,
    read by no check and absent from its `refs.json`; a site already cited is checked in `refs.json`'s `citations`, not by grep.
  - Pitfall: a site in a file with no comment form (`.json`) cannot be cited: list it in the notes as uncited and say why,
    and count it in the run's figures. A file of a kind `procedure/close/scope.rs`'s `opener` does not read is refused at the
    close-out: mend its table (485 T23 added TOML and YAML), never leave the site uncited.
  - Pitfall: a site in a GUARD FILE (`l7r_shared::guard_files::named`: `rust/guard/src/` and `rust/guard/shared/src/` but
    their tests, the guard's `Cargo.toml`, the root `Makefile`, a `-hooks.sh` under `scripts/`, `.claude/settings.json`) is
    refused a plain write. From a shell, end the command with a trailing comment, `<command>  # GUARD_EDIT_OK: PROCESS: <IDENT>
    citation comment lines only` (a marker inside the text written does not count); with the Edit tool, run `make guard-edit
    FILE=<the file> WHY="<the same reason>"` first (the root `Makefile` takes only this). The hand-in then carries
    `GUARD="<the same reason>"` on `make builder-done`, which refuses a changed guard file without it. 485 T33's writes to
    `rust/guard/` and the `Makefile` were refused twice before it took the marker (485 T37).
  - Note each DUPLICATE - a rule another decision also records - in the source notes with both idents, and cite its site to
    both, the owner's first, a line each where either has a summary (`summary.rs` refuses `PROCESS: <OWNER>, <IDENT>` then;
    the two names on one line only where neither has one): the close-out's scope holds a file that cites this ident. Where the
    owner is converted, name the duplicate for the GM's deduplication; where it is unconverted, file the note against the
    owner's conversion, `make task-add` naming both idents and the site, since the owner's directory is outside this task's
    scope (the GM 2026-12-13: "we probably will end up with rules recorded across multiple process decisions which are
    actually just the same").
  - A POINTER RULE - a rule saying a behavior is another ident's (`NO_POLLING.producer_elsewhere` names
    `WAIT_BOUNDED_BY_PRODUCER`'s proof of life, ceiling and self-match refusal) - is cited at each site of what it points to,
    the owner first and the pointer rule after, a line each, as a duplicate is. It records nothing a second time, so no
    duplicate note or task is filed for it. Uncited, it has no site any check reads. 485 T33 cited 5 such sites this way.
  - A BEHAVIOR NO CARD RULE NAMES, found at a site in the decision's own code (`no_poll_hooks/waiter.rs`, 477 T397), is cited
    to the ident alone, the bare `PROCESS: <IDENT>`, and filed (`make task-add`) to name its rule or rule it another
    ident's. No rule is written for it in the conversion: its owner is a ruling of its own (477 T399 proposed T397's waiter
    for a new ident, while 485 T34 named it on `NO_POLLING`'s card), and the conversion captures recorded rules. One found
    outside the decision's code, its owner unsettled, is not cited to this ident: it is filed alone (`sleep.rs`, 485 T36).
  - The ROOT `CLAUDE.md` loads on every session launch; each of its sections keeps one line a rule and names its full text
    (383 D44). Where that full text carries the instruction, cite the full-text page, not the root, and list the root's line
    in the notes as carried there. Cite the root only for an instruction no full-text page holds. 485 T33's citation of its
    line 87 added 136 bytes to every launch, although `efficiency-tooling/part-4.md` line 46 says the same ("never poll").
  - Not done here: the `rust/*/guide/` table rows the decision's sites replace retire per cluster, and only once the file index
    built from the module headers exists (the GM 2026-12-13 on the guides: "what the heck is it even for?!?!"); list each such
    row in the source notes for that retirement.

- Write no other decision's rule or behavior into the directory, in the conversion and in a fix round alike (485 T32): where
  the text needs one, it names the owning ident and points to `docs/process/<OWNER>/`; where no ident owns it yet, it says so
  and names the task filed for that owner (`make task-add`).
  - Pitfall: 485 T24's close-out ran `process-format` three times, 7, 7 and 13 BROKEN; 9 of the third run's 13 fell on text its
    fix rounds wrote, five of them statements of the gate-write guard's behavior, which no ident owns yet (485 T25).

Before the hand-in, check the directory against the six content rules of `process-format.md` below: they drew 269 of the 520
format findings on ten decisions (69% of those beside `tested_behaviors_stated`'s 131), and 65 of the third runs' 103 fell on
text an earlier run had seen (485 T135). Each is judged on meaning, so the check is the builder's own read.

- `history_on_change`: each `<feature> T<n>` the ident's citing code and tests name (`make process-history-gaps IDENT=`
  lists those history.md lacks) that changed a rule's behavior has an entry weighing it; the notes call the rest no change.
  - Pitfall: 64 findings, each a task the code credits with a change no entry names.
- `reasons_sourced`: each entry's reason read against the line of the task it names; a figure or cause it lacks is cut.
  - Pitfall: 59 findings, a reason restated in other words or a figure its source does not give.
- `decisions_weighed`: each Taken or Rejected bullet holds the options, the choice and why; one recording what was done - a
  test added, a suite's count, a red-first - is cut, and the GM's words are named by feature and task, never quoted.
  - Pitfall: 54 findings, most a Taken bullet recording a check run.
- `scope_and_reason`: each card rule says where it stops and the boundary's own reason from its source, or `why.md`
  says it is unexplained.
  - Pitfall: 42 findings, a boundary with no reason, or the rule's own reason given for it.
- `rules_testable`: for each card rule the card and `why.md` alone answer "in this case, what fires, which escape with its
  exact command, what do I do instead"; a rule with none says it has no escape.
  - Pitfall: 27 findings, an escape named without its command (`OVER=` with no `make guard-messages`) or no "instead".
- `quantities_stated`: each knob, cap or bound the card or `why.md` names carries its value and basis (GUESS, a measured
  figure, a ruling) there too.
  - Pitfall: 23 findings, a knob named bare (`LANE_HEARTBEAT_S`, `POLL_CHECK_S`).

The builder hands in with `make builder-done` once its source notes are written, MSG's body carrying `Leaves open: <task>`:
the hand-in's own tick (486 T05, `hand_in/own_tick.rs`) refuses a procedure task until its close-out is recorded, so its box is
left open and the close-out ticks it after `make procedure-close` (485 T75; 485 T57 found it). The close-out is the session's one
run of the saved `close-out` workflow, its dispatches being ones a builder may not make (483 T36's line). A change to this procedure the run shows is needed is filed
(`make task-add`) for the session to write, never made in the hand-in, and the run's figures are the session's too:
`make procedure-close`'s scope (`procedure/close/scope.rs`) refuses `docs/process/procedures/` and
`docs/records/measurements/` in a conversion's diff (485 T32; 485 T24's procedure changes were ruled to ride with it once,
ask:t24-procedure-close).

## Close-out

Run after the hand-in by ONE run of the saved `close-out` workflow (`.claude/workflows/close-out.js`, 485 T133; the GM
2026-12-16: "scripting the close-out sequence since making things mechanical is almost always a win"), a wave of idents one
run each: each judgment an agent of its type, each branch a condition on its verdict, each `make` a `close-out-runner` step,
the steps in this order; the task is ticked, pushed and passed by the
landing's first pass only once its record below is written (plan D5, D6; 485 T04).

<!-- PROCESS: ROUND_ARBITER_RULES_AT_TRIPWIRE -->

- process-format under its stopping rule: `make process-format-bundle IDENTS=<IDENT>` (later runs `PREVIOUS=`), one `process-format` dispatch on it,
  each BROKEN finding applied by the verdict-apply step (`docs/process/procedures/verdict-apply.md`, 485 T132), a finding it
  sets aside fixed by a fix-round builder briefed from the verdict (it reads the source notes first). At most two fix
  rounds (`fix_rounds`); the third run's findings are classed (`third_run_classed`), those on text a fix wrote or on a file new
  to the bundle fixed with no further run (`new_ground_fixed`), and those on text an earlier run saw put to the round arbiter
  in one `make arbiter-ask` (`old_text_to_arbiter`), whose ruling binds. Closes on the last run's verdict passing, or an
  arbiter ruling of accept.
  - Pitfall: in the pilot's runs after the first, 27 of 31 findings fell on text an earlier run had read whole (483 T31), so a
    run past the rule's last finds little new ground; process-format took 2.6 of the trial's minutes (5%).
  - Pitfall: a run does not find fewer as the rounds go - the citation trials' three runs found 31, 29 and 17 (485 T65), 15, 7
    and 9 (T67) and 22, 9 and 16 (T66), a third run finding a new gap in text earlier runs passed in three of the four
    conversions (485 T121) - so the third run's findings are classed, never read as the directory converging.
- No decision quiz (485 T130, the GM 2026-12-16: "presumably we don't need the quiz going forward"): it was the trials'
  check (plan D7), measured at 8.7% of five close-outs' weighted cost (2.5M of 29.2M) before its fix rounds, so the close-out
  runs none and `make procedure-close` asks none; `make decision-quiz IDENT=<IDENT>` stays for a hand run.
  - Pitfall: what the quiz caught, a reason restated from memory (the pilot's Q9), is now the working checklist's sourced
    reasons and process-format's to catch.
- The process claims triage: `make claims-triage KIND=process`, its reply recorded by `make claims-triaged KIND=process
  BUNDLE=<dir> REPLY=<file>`, each claim it names TOUCHES going on to `process-drift`. Kept beside process-format because that
  judges the directory against its sources, never whether each `PROCESS:` citation in the code still matches the rewritten
  text (spec US2 scenario 3).
  - Pitfall: a citation whose ident's rule was rewritten stays unjudged where only the directory is reviewed.
  - Where no claim is owed a triage, `make claims-triage KIND=process` writes its own `NONE` reply and prints its path as
    `TRIAGE=` (485 T20); a triage's `triage.json` names the claims owed nothing `checked`, which `make procedure-close` takes.
- The ident's new citations judged: `make claims-bundle KIND=process IDENT=<IDENT>` bundles every claim citing the ident
  that owes `process-drift` (new, or its unit moved), one `process-drift` dispatch on its MANIFEST, its reply recorded by
  `make claims-checked KIND=process BUNDLE=<dir> REPLY=<file>`; it prints that none is owed where none is (485 T28).
  - Pitfall: the triage shows only claims whose decision text moved, so a citation the run added is never in it (485 T24's
    18 new citations, its triage `NONE`).
- The run's figures (485 T23; the GM's gate of 2026-12-13: the citation trials' results go to him, and the rollout to the other
  decisions waits on his go): the session writes `docs/records/measurements/<date>/citation-trials/<IDENT>.md` with the run's
  wall-clock minutes and tokens (the builder's and each close-out dispatch's), the sites found, those left uncited (with why), the sites
  missed (found later by a check or a review, each with what found it), the duplicates and how each was cited, and each change the run shows this
  procedure needs, read from the source notes' site list and the hand-in. A run whose figures are missing is no trial result.
  The session commits the file, and each procedure change, in its own commit, never in the task's hand-in (485 T32).
  - Pitfall: a missed site is known only after the close-out's checks and the claims triage, so the figures are written last,
    and a site found after it is added to the file with what found it.
- The record: `make procedure-close F=<feature> T=<task> FORMAT=<the last verdict file>
  TRIAGE=<the claims-triaged reply>` (485 T04) checks each, and the task's diff against the opening check's scope, and
  writes the task's row into `plan-review.json` as the plan review's verdict is written, `as: procedure`; a refusal names the
  evidence missing, with no escape. Then `make tick F=<feature> T=<task>` ticks the box the hand-in left open (485 T75).
