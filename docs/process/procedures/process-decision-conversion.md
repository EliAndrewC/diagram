# The process-decision conversion procedure

Load this file when: your task line carries `[procedure: process-decision-conversion]` (you convert, rewrite or change one
process decision's directory, `docs/process/<IDENT>/`, into the format `docs/process/process-format.md` sets), or you are the
session closing such a task.

Feature 485 T01 (spec US2 scenarios 1-3, FR-005, FR-006; plan D2, D4, D6, D7, D9). The three parts below are read by
`karo_records::procedure` (485 T02): the `## ` headings in this order, the `replaces:` line under the first, a checklist step a
list line and its pitfall a nested line under it. A task of this kind skips the plan section, its Approach block, `make decide`
and the plan review; the close-out below is what replaces the plan review's judgment and the default's close (spec US1
scenarios 4 and 5). The lane's mechanical checks (`make quick`, the batch gate) stand as for every task. The figures are 483
T33's trial (`NO_POLLING`, 2026-12-12, 50.5 min of wall clock; `F485/request.md`, the measurement).

<!-- PROCESS: PROCEDURE_BY_TASK_KIND.own_procedure_named -->

## Opening check

<!-- PROCESS: PROCEDURE_BY_TASK_KIND.close_out_replaces_review -->
<!-- PROCESS: PROCEDURE_BY_TASK_KIND.opening_check_first -->
<!-- PROCESS: PROCEDURE_BY_TASK_KIND.one_decision_in_scope -->
replaces: plan review

Run by `make builder-brief` before it takes the pool tree, so before any edit (plan D4, 485 T03); a refusal names the task and
the default, re-filing it without the tag, with no escape. A lane repair's brief (the task's own change, sent back red)
and a fix-up's do not run it: they mend a change whose scope the first brief checked, and that change may have un-cited files
the check would then refuse (485 T155, `builder_brief/procedure.rs`); `make procedure-close` still asks the scope.

- The task line names exactly one ident in backticks, and `docs/process/<IDENT>/` is a directory at the tree's base.
- The scope is built at the brief, at the tree's base (490 T72): that directory, the comment lines of each file citing `PROCESS:
  <IDENT>` and of its tests, those of each file stating its
  rule in an `Asserts` line (495 T60), and the conversion's own records under `specs/open/features/<feature>/`, a standalone
  task it files among them (S2052).
  - A change reaching past the directory and the comment lines citing it (a guard's behavior, a check's code) is not of this
    kind: it runs the default, or is split into a conversion task and a default task (spec US2 scenario 5). The close-out's record
    refuses a diff that reaches past the scope, built again at the task's commits (`make procedure-close`, plan D6), and
    `make builder-done` asks the same of the work first, naming each file out of scope (495 T60).
  <!-- PROCESS: PROCEDURE_BY_TASK_KIND.queued_at_filing -->
  - `make task-add PROCEDURE=process-decision-conversion` writes what the task changes into its file, `touches:` the ident's
    directory alone, by which the scheduler keeps another task on it from running beside it.
- Before the first edit the builder reads `docs/process/process-format.md` whole: its checked rules, judged rules, stopping
  rule, source notes and capture rules.

<!-- PROCESS: DECISION_FILES_HELD_TO_FORMAT.format_before_citations -->
Before the brief, the session's (485 T32): a citation run (the working checklist's site list and citations, 485 T23) on a
decision that has passed no `process-format` run since its conversion first runs `process-format` once on its directory, as the
close-out does, its BROKEN findings fixed by a fix round (`verdict-apply.md`'s), and the
citation task is briefed after; the close-out's runs then judge the citations, not the earlier conversion's text. Pitfall: 485 T24's first close-out run found 7 BROKEN, all in the
earlier conversion's text, not the citations (`docs/process/CLOSE_OUT_RUN_BY_SCRIPT/measurements/2026-12-15/citation-trials/GATE_PREFLIGHT_FIRST.md`).
`make builder-brief` holds it (485 T44): a task's first brief on an ident already in the new layout is refused until the run's
passing reply, or the round arbiter's ruling on the format trigger, is saved as `<IDENT>-verdict.md` beside its bundle under
`<git common dir>/karo-process-format/<run>/`; the refusal names the run. Pitfall: 485 T39's brief passed `COORDINATOR_KEPT_AWAKE`
with no bundle ever written for it, so its close-out judged the old text with the citations (T42).

## Working checklist

<!-- PROCESS: BUILDER_CONTEXT_CAP.conversion_reads_in_parts -->

- List the sources before reading any, in the source notes: `<git common dir>/karo-handoffs/<feature>-<task>-sources.md`
  (process-format.md's `source_notes`; 477 T410), a bullet a source - the commit, the feature and task with its spec, plan or
  research item, the ruling, the file - with its path and its BYTES (`wc -c <files>`; `make plan-section T= F= | wc -c` for a
  plan section). One over 10,000 bytes (a GUESS) is marked `by grep` and never read whole, the ident's own `decision.md` and
  `history.md` excepted; the bytes to be read whole, at about 2 a token (4 a token came to about half of what trials 7 and 8 took
  in context, 495 T61), stay well under the builder's 300,000-token cap (`BUILDER_CONTEXT_CAP`). As each is read, its bullet
  gains the line and the reasons and figures taken from it into which file of the directory. The notes are
  outside the tree and in no diff; `make builder-brief` names them in the task's later briefs, and a fix round reads them first,
  rereading a source only for what they lack.
  - Pitfall: reading sources took 15.0 of the trial's 50.5 min (30%), and its fix round 1 reread every source the conversion
    had read, 6 of its 14.7 min (477 T410's line).
- Read less before you write (495 T61): read `docs/process/conversion-reading.md` before the first source - how a source,
  a test file, an old task and a repository grep are read, and when the source notes begin.
  - Pitfall: the builders of trials 7 and 8 passed the 300,000-token cap, reading source, models and old plan sections whole.
- Write each part of the directory as soon as its sources are read, a file a command, before opening the next part's sources
  (495 T25); each source is read once:
  1. `decision.md` and the rulings it cites: write `CLAUDE.md`, `why.md`, `history.md` and `ident.json` from them, delete
     `decision.md`. Leave `refs.json` to `make builder-checks` and the hand-in, which write it (516 T19).
  2. The rule sites, one file at a time: `grep -n` the file for the rule's words and the commands it names, read about
     15 lines around each hit and not the whole file, cite the site, add to `why.md` the limit it shows - or, where the code does less or other
     than the old `decision.md` says, the fault it is (`decision_as_decided`, `conversion-content-rules.md`) -, note it, and only then open the
     next.
  3. `make process-history-gaps IDENT=<IDENT>`, which reads the citations step 2 wrote: an entry for each task that changed a rule.
  4. `make process-untested-fold IDENT=<IDENT>` once `untested_by_design` is written: one entry for a test file or `tests/` directory
     of one reason (495 T29), never one a test.
  - Pitfall: trial 6's first builder (495 T23) read for 5 minutes, 98 result blocks in batches of up to 30 KB, three source
    files and the 449 plan sections whole, reached 318,876 tokens and lost the one command that would have written the
    directory; a second builder started from its handoff.
- Run the cheap checks first: `scripts/gates/karo-gate.sh check process-idents --delta .`, which writes a missing or stale
  `refs.json` itself (516 T19), then `make doc-checks`: every check of quick but its engine build, which a light tree refuses, its text, size and
  ident checks first, so a red on them comes back in seconds (477 T409, 500 T35). Where a citing comment in a
  crate changed, `make builder-checks CRATE="<that crate>"` after.
  <!-- PROCESS: GATE_PREFLIGHT_FIRST.quick_engine_last -->
  - Pitfall: quick, then run whole, went red on cheap text checks (`escapes_backticked`, md-size) after about 100 s, twice in the
    trial's conversion and once in its fix round 1 (477 T409's line); quick, process-refs and builder-checks took 8.6
    of its minutes (17%).
- Take every reason from the source it names - the feature and task's line, the ruling, the GM's words by feature and task -
  and write it from that text open beside you, never restated from memory (process-format.md's `reasons_sourced`); where no
  source gives a boundary's reason, `why.md` says it is unexplained (`scope_and_reason`). Which commit brought a rule or a value in:
  `make word-origin WORD="<its words>"`, never `git log -S` over the tree.
  - Pitfall: the pilot's quiz answered its Q9 confidently wrong from a reason restated from memory (process-format.md, "The
    capture rules").
<!-- PROCESS: DECISION_FILES_HELD_TO_FORMAT.tests_name_their_rule -->
<!-- PROCESS: PROCESS_CITATION_FORM.every_rule_site_cites -->
- List every SITE of the decision's rules in the source notes, each with its path and line, the rule it carries and whether it
  was cited before, and cite each in a comment, the bare `PROCESS: <IDENT>[.<rule>]`, as step 2 above reaches it (485 T23). A TEST names its rule
  as `// Asserts <IDENT>.<rule>.` (`#` in a guard suite), a comment line of its own: no other form passes (495 T80). READ
  `docs/process/conversion-sites.md` before the first citation: what a site is, how to search for one, the citation's form, a
  guard file's marker, and what a duplicate, a pointer rule, a behavior no rule names and the root `CLAUDE.md` take.
  - Pitfall: a search by the ident alone misses the sites; search by each rule's own words and the commands and paths it names.

- Write no other decision's rule or behavior into the directory, in the conversion and in a fix round alike (485 T32): where
  the text needs one, it names the owning ident and points to `docs/process/<OWNER>/`; where no ident owns it yet, it says so
  and names the task filed for that owner (`make task-add`).
  - Pitfall: 485 T24's close-out ran `process-format` three times, 7, 7 and 13 BROKEN; 9 of the third run's 13 fell on text its
    fix rounds wrote, five of them statements of the gate-write guard's behavior, which no ident owns yet (485 T25).

- Before the hand-in, check the directory against `process-format.md`'s six content rules, `decision_as_decided` and `behavior_named`,
  as `docs/process/conversion-content-rules.md` sets them out, each read on meaning by the builder (485 T135, 495 T34, 500 T84).
  `decision_as_decided`: the card states the decision, never what drifted code does; the difference is a fault filed for the code.
  - Pitfall: the six drew 269 of the 520 format findings on ten decisions, 65 of the third runs' 103 on text an earlier
    run had seen.

The builder hands in with `make builder-done` once its source notes are written, MSG's body carrying `Leaves open: <task>`:
the hand-in's own tick (486 T05, `hand_in/own_tick.rs`) refuses a procedure task until its close-out is recorded, so its box is
left open and the close-out ticks it after `make procedure-close` (485 T75; 485 T57 found it). A filed task the conversion
builds whole is named on the same command as `ALSO=T<n>`: its box waits with the task's, and the close-out's `make tick` of
the task ticks it after, built inside it (495 T73). The close-out is a task
of its own, which the hand-in files and points that line at (500 T62, `close-out.md` here): a light builder's one run of the saved
`close-out` workflow. A change to this procedure the run shows is needed is filed
(`make task-add`) for the session to write, never made in the hand-in, and the run's figures are the session's too:
`make procedure-close`'s scope (`procedure/close/scope.rs`) refuses `docs/process/procedures/` and
`docs/process/CLOSE_OUT_RUN_BY_SCRIPT/measurements/` in a conversion's diff (485 T32).

## Close-out

Run after the hand-in by the conversion's close-out task (`close-out.md`, 500 T62), ONE run of the saved `close-out` workflow
(`.claude/workflows/close-out.js`, 485 T133), a wave of idents one run each: each judgment an agent of its type, each branch a condition on its verdict, each `make` a `close-out-runner` step.
The first format run and the first claims pass judge the text as handed in at once, their fixes then applied one after another, the
format's first; every verdict is recorded at its bundle's fingerprints, so the triage and the citations' judging run again after the
format runs wherever a fix moved the text. The rest runs in this order; the task is ticked, pushed and passed by the
landing's first pass only once its record below is written (plan D5, D6; 485 T04).

<!-- PROCESS: ROUND_ARBITER_RULES_AT_TRIPWIRE -->
<!-- PROCESS: CLOSE_OUT_RUN_BY_SCRIPT.order_is_code -->
<!-- PROCESS: CLOSE_OUT_RUN_BY_SCRIPT.same_text_read_at_once -->
<!-- PROCESS: CLOSE_OUT_RUN_BY_SCRIPT.text_fix_applied -->

<!-- PROCESS: DECISION_FILES_HELD_TO_FORMAT.two_fix_rounds -->
- process-format under its stopping rule: `make process-format-bundle IDENTS=<IDENT>` (later runs `PREVIOUS=`), one `process-format` dispatch on it,
  each BROKEN finding applied by the verdict-apply step (`verdict-apply.md` here, 485 T132), a finding it
  sets aside completed from the code by `fix-reader`, its rest a fix-round builder's (490 T68). At most two fix
  rounds (`fix_rounds`); the third run's findings are classed (`third_run_classed`), those on text a fix wrote or on a file new
  to the bundle fixed with no further run (`new_ground_fixed`), and those on text an earlier run saw put to the round arbiter
  in one `make arbiter-ask` (`old_text_to_arbiter`), whose ruling binds. Closes on the last run's verdict passing, or on
  that ruling, whichever of `continue`, `accept` and `process-fault` it is (485 T29), once
  the fixes and any fourth run it orders are made (`make procedure-close` does not refuse a missing run yet, 527 T67).
  - Pitfall: in the pilot's runs after the first, 27 of 31 findings fell on text an earlier run had read whole (483 T31), so a
    run past the rule's last finds little new ground.
  - Pitfall: a run does not find fewer as the rounds go - the citation trials' three runs found 31, 29 and 17 (485 T65), 15, 7
    and 9 (T67) and 22, 9 and 16 (T66), a third run finding a new gap in text earlier runs passed in three of the four
    conversions (485 T121) - so the third run's findings are classed, never read as the directory converging.
<!-- PROCESS: DECISION_TESTED_BY_BLIND_QUIZ.run_by_hand -->
- No decision quiz (485 T130, the GM 2026-12-16: "presumably we don't need the quiz going forward"): it was the trials'
  check (plan D7), so the close-out runs none and `make procedure-close` asks none; `make decision-quiz IDENT=<IDENT>` stays
  for a hand run.
  - Pitfall: what it caught (the pilot's Q9) is now `reasons_sourced`'s to catch.
- The process claims triage: `make claims-triage KIND=process IDENT=<IDENT>`, the ident's own claims alone, so that no two
  close-outs judge the same ones, its reply recorded by `make claims-triaged KIND=process BUNDLE=<dir> REPLY=<file>`, each claim it names TOUCHES going on to `process-drift`. Kept beside process-format because that
  judges the directory against its sources, never whether each `PROCESS:` citation in the code still matches the rewritten
  text (spec US2 scenario 3).
  - Where no claim is owed a triage, `make claims-triage KIND=process` writes its own `NONE` reply and prints its path as
    `TRIAGE=` (485 T20); a triage's `triage.json` names the claims owed nothing `checked`, which `make procedure-close` takes.
  - The reply is saved with its bundle's `triage.json` beside it (511 T13): `make procedure-close` reads there which claims the triage
    showed, so a reply that names only other decisions' claims stands with that file and is refused without it.
<!-- PROCESS: CLOSE_OUT_RUN_BY_SCRIPT.new_citations_judged -->
- The ident's new citations judged: `make claims-bundle KIND=process IDENT=<IDENT> OLD=<IDENT>` bundles every claim citing the ident
  that owes `process-drift` (new, or its unit moved), one `process-drift` dispatch on its MANIFEST, its reply recorded by
  `make claims-checked KIND=process BUNDLE=<dir> REPLY=<file>`; it prints that none is owed where none is (485 T28).
  - Pitfall: the triage shows only claims whose decision text moved, so a citation the run added is never in it (485 T24's
    18 new citations, its triage `NONE`).
  <!-- PROCESS: CLOSE_OUT_RUN_BY_SCRIPT.old_decision_names_the_side -->
  - `OLD=` puts the old `decision.md` and `history.md` beside the new text (500 T98): a claim is the code's fault only where they or a
    recorded ruling decided what the code does not do (`decided: "<words>"`); where the new text says more, or the code states its
    behavior as chosen, the text is mended.
  <!-- PROCESS: CLOSE_OUT_RUN_BY_SCRIPT.faults_filed_not_fixed -->
  - DRIFTED claims whose fix is code are filed, one task a source file (494 T62; `DETECTION=1` where one lets a wrong write
    through), named in `history.md` by a runner step and settled for this close (490 T80); one on the text goes to
    `verdict-apply`, a builder taking what it leaves (490 T91), then the arbiter; effect `none` starts no second run.
    One an open task of the conversion's builder holds is settled by that task, never filed again (500 T87); the run's line names
    it, and each entry of the run's `filed` that matched no claim.
- The closing run (process-format.md's `closing_run`, 495 T22): what was written after the last format run judged once, on its
  diff; what is left goes to the arbiter as `<IDENT>-format-close`.
  - Where it changed the decision's text, the triage and the citations' judging run once more before the record (511 T13), a claim
    whose fix is the text going to the arbiter.
- The run's figures (485 T23; the GM's gate of 2026-12-13): the session writes them after the close-out's checks, as
  `docs/process/conversion-figures.md` sets them out - the file under `docs/process/CLOSE_OUT_RUN_BY_SCRIPT/measurements/<date>/citation-trials/`
  and the trial's line in a file of its own under `docs/process/audits/citation-trials/`, committed apart from the hand-in.
  - Pitfall: a missed site is known only after the close-out's checks and the claims triage, so the figures are written last.
- The record: `make procedure-close F=<feature> T=<task> FORMAT=<the last verdict file>
  TRIAGE=<the claims-triaged reply>` (485 T04) checks each, and the task's diff against the opening check's scope, and
  writes the task's row into the plan review's record, outside git, as the plan review's verdict is written, `as: procedure`; a refusal names the
  evidence missing, with no escape. Then `make tick F=<feature> T=<task>` ticks the box the hand-in left open (485 T75), and each task its hand-in named under `ALSO=` after it (495 T73).
