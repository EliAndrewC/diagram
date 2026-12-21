# The process-decision conversion procedure

Load this file when: your task line carries `[procedure: process-decision-conversion]` (you convert, rewrite or change one
process decision's directory, `docs/process/<IDENT>/`, into the format `docs/process/process-format.md` sets), or you are the
session closing such a task.

Feature 485 T01 (spec US2 scenarios 1-3, FR-005, FR-006; plan D2, D4, D6, D7, D9). The three parts below are read by
`l7r_records::procedure` (485 T02): the `## ` headings in this order, the `replaces:` line under the first, a checklist step a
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
- The scope is built at the brief, at the tree's base (490 T72): that directory, the comment lines of each file citing `PROCESS:
  <IDENT>` and of its tests, those of each file stating its
  rule in an `Asserts` line (495 T60), and the conversion's own records under `specs/<feature>/`. A path the queue entry's `files=` lists
  outside it is refused; one the scope held when it was listed has gone stale and is only named on stderr.
  - A change reaching past the directory and the comment lines citing it (a guard's behavior, a check's code) is not of this
    kind: it runs the default, or is split into a conversion task and a default task (spec US2 scenario 5). The close-out's record
    refuses a diff that reaches past the scope, built again at the task's commits (`make procedure-close`, plan D6), and
    `make builder-done` asks the same of the work first, naming each file out of scope (495 T60).
  - `make task-add PROCEDURE=process-decision-conversion` queues the task when it files it (485 T18), `files=` the ident's directory
    alone; filed outside the coordinator's tree, it prints the `make queue-add` to run there.
- Before the first edit the builder reads `docs/process/process-format.md` whole: its checked rules, judged rules, stopping
  rule, source notes and capture rules.

Before the brief, the session's (485 T32): a citation run (the working checklist's site list and citations, 485 T23) on a
decision that has passed no `process-format` run since its conversion first runs `process-format` once on its directory, as the
close-out does, its BROKEN findings fixed by a fix round (`verdict-apply.md`'s), and the
citation task is briefed after; the close-out's runs then judge the citations, not the earlier conversion's text. Pitfall: 485 T24's first close-out run found 7 BROKEN, all in the
earlier conversion's text, not the citations (`docs/records/measurements/2026-12-15/citation-trials/GATE_PREFLIGHT_FIRST.md`).
`make builder-brief` holds it (485 T44): a task's first brief on an ident already in the new layout is refused until the run's
passing reply, or the round arbiter's ruling on the format trigger, is saved as `<IDENT>-verdict.md` beside its bundle under
`<git common dir>/l7r-process-format/<run>/`; the refusal names the run. Pitfall: 485 T39's brief passed `COORDINATOR_KEPT_AWAKE`
with no bundle ever written for it, so its close-out judged the old text with the citations (T42).

## Working checklist

- List the sources before reading any, in the source notes: `<git common dir>/l7r-handoffs/<feature>-<task>-sources.md`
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
- Read less before you write (495 T61):
  - A source or test file: `grep -n`, then about 15 lines around each hit (a GUESS); whole only where a rule cannot be stated
    without it, and then once.
  - No directory of another decision is read as a model: `docs/process/process-format.md` is the model.
  - An old task: its line first, then of its plan section only the part that holds the reason
    (`make plan-section T= F= | grep -n -A15 "<the reason's words>"`).
  - A grep over the repository prints file names and counts first (`git grep -c`), then the lines of the files chosen.
  - The source notes are begun with the first source read, and the card, `why.md` and `history.md` are written from them as each
    rule is settled, so nothing is read twice.
  - Pitfall: the builders of trials 7 and 8 passed the cap, 245,000 and 254,000 tokens of it used at their first write of
    `CLAUDE.md`. They had read guard, tool and test source whole (27,000 and 35,000), other decisions' directories as models
    (12,000 each, one of them four times in trial 7), greps over the repository and the rest (19,000 each) and old plan
    sections whole (14,000 in two calls of trial 8); measured 2026-12-19 from their transcripts, the parts at four characters
    a token. What reading less may lose is a behavior or a reason: the format review names it.
- Write each part of the directory as soon as its sources are read, a file a command, before opening the next part's sources
  (495 T25); each source is read once:
  1. `decision.md` and the rulings it cites: write `CLAUDE.md`, `why.md`, `history.md` and `ident.json` from them, delete
     `decision.md`, and run `make process-refs IDENT=<IDENT>`, which takes the new layout alone.
  2. The rule sites, one file at a time: `grep -n` the file for the rule's words and the commands it names, read about
     15 lines around each hit and not the whole file, cite the site, add to `why.md` the limit it shows, note it, and only then open the
     next; `make process-refs` after each file.
  3. `make process-history-gaps IDENT=<IDENT>`, which reads the citations step 2 wrote: an entry for each task that changed a rule.
  4. `make process-untested-fold IDENT=<IDENT>` once `untested_by_design` is written: one entry for a test file or `tests/` directory
     of one reason (495 T29), never one a test.
  - Pitfall: trial 6's first builder (495 T23) read for 5 minutes, 98 result blocks in batches of up to 30 KB, three source
    files and the 449 plan sections whole, reached 318,876 tokens and lost the one command that would have written the
    directory; a second builder started from its handoff.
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

Then read `history.md` once more, entry by entry, for a seventh (495 T34):

- `behavior_named`: each behavior an entry weighs that still stands has a rule on the card, the entry's Taken bullet and its
  `why.md` paragraph name that rule, and `refs.json`'s `citations` (written by `make process-refs`) list a site citing
  `<IDENT>.<rule>`; one lacking any of the three gets it before the hand-in. A behavior withdrawn since needs none, and a site
  in a file with no comment form is noted as uncited (`docs/process/conversion-sites.md`).
  - Pitfall: trial 6's history weighed what a push's escape skips and the card gave the escape as an unnamed line, cited
    nowhere; the one comment line it lacked took a builder's round of 13.64 min and 1,142,036 tokens (495 T28).

The builder hands in with `make builder-done` once its source notes are written, MSG's body carrying `Leaves open: <task>`:
the hand-in's own tick (486 T05, `hand_in/own_tick.rs`) refuses a procedure task until its close-out is recorded, so its box is
left open and the close-out ticks it after `make procedure-close` (485 T75; 485 T57 found it). A filed task the conversion
builds whole is named on the same command as `ALSO=T<n>`: its box waits with the task's, and the close-out's `make tick` of
the task ticks it after, built inside it (495 T73). The close-out is the session's one
run of the saved `close-out` workflow, its dispatches being ones a builder may not make (483 T36's line). A change to this procedure the run shows is needed is filed
(`make task-add`) for the session to write, never made in the hand-in, and the run's figures are the session's too:
`make procedure-close`'s scope (`procedure/close/scope.rs`) refuses `docs/process/procedures/` and
`docs/records/measurements/` in a conversion's diff (485 T32).

## Close-out

Run after the hand-in by ONE run of the saved `close-out` workflow (`.claude/workflows/close-out.js`, 485 T133), a wave of idents
one run each: each judgment an agent of its type, each branch a condition on its verdict, each `make` a `close-out-runner` step,
the steps in this order; the task is ticked, pushed and passed by the
landing's first pass only once its record below is written (plan D5, D6; 485 T04).

<!-- PROCESS: ROUND_ARBITER_RULES_AT_TRIPWIRE -->

- process-format under its stopping rule: `make process-format-bundle IDENTS=<IDENT>` (later runs `PREVIOUS=`), one `process-format` dispatch on it,
  each BROKEN finding applied by the verdict-apply step (`verdict-apply.md` here, 485 T132), a finding it
  sets aside completed from the code by `fix-reader`, its rest a fix-round builder's (490 T68). At most two fix
  rounds (`fix_rounds`); the third run's findings are classed (`third_run_classed`), those on text a fix wrote or on a file new
  to the bundle fixed with no further run (`new_ground_fixed`), and those on text an earlier run saw put to the round arbiter
  in one `make arbiter-ask` (`old_text_to_arbiter`), whose ruling binds. Closes on the last run's verdict passing, or an
  arbiter ruling of accept.
  - Pitfall: in the pilot's runs after the first, 27 of 31 findings fell on text an earlier run had read whole (483 T31), so a
    run past the rule's last finds little new ground.
  - Pitfall: a run does not find fewer as the rounds go - the citation trials' three runs found 31, 29 and 17 (485 T65), 15, 7
    and 9 (T67) and 22, 9 and 16 (T66), a third run finding a new gap in text earlier runs passed in three of the four
    conversions (485 T121) - so the third run's findings are classed, never read as the directory converging.
- No decision quiz (485 T130, the GM 2026-12-16: "presumably we don't need the quiz going forward"): it was the trials'
  check (plan D7), so the close-out runs none and `make procedure-close` asks none; `make decision-quiz IDENT=<IDENT>` stays
  for a hand run.
  - Pitfall: what it caught (the pilot's Q9) is now `reasons_sourced`'s to catch.
- The process claims triage: `make claims-triage KIND=process`, its reply recorded by `make claims-triaged KIND=process
  BUNDLE=<dir> REPLY=<file>`, each claim it names TOUCHES going on to `process-drift`. Kept beside process-format because that
  judges the directory against its sources, never whether each `PROCESS:` citation in the code still matches the rewritten
  text (spec US2 scenario 3).
  - Where no claim is owed a triage, `make claims-triage KIND=process` writes its own `NONE` reply and prints its path as
    `TRIAGE=` (485 T20); a triage's `triage.json` names the claims owed nothing `checked`, which `make procedure-close` takes.
- The ident's new citations judged: `make claims-bundle KIND=process IDENT=<IDENT>` bundles every claim citing the ident
  that owes `process-drift` (new, or its unit moved), one `process-drift` dispatch on its MANIFEST, its reply recorded by
  `make claims-checked KIND=process BUNDLE=<dir> REPLY=<file>`; it prints that none is owed where none is (485 T28).
  - Pitfall: the triage shows only claims whose decision text moved, so a citation the run added is never in it (485 T24's
    18 new citations, its triage `NONE`).
  - DRIFTED claims whose fix is code are filed, one task a source file (494 T62; `DETECTION=1` where one lets a wrong write
    through), named in `history.md` by a runner step and settled for this close (490 T80); one on the text goes to
    `verdict-apply`, a builder taking what it leaves (490 T91), then the arbiter; effect `none` starts no second run.
- The closing run (process-format.md's `closing_run`, 495 T22): what was written after the last format run judged once, on its
  diff; what is left goes to the arbiter as `<IDENT>-format-close`.
- The run's figures (485 T23; the GM's gate of 2026-12-13: the citation trials' results go to him, and the rollout to the other
  decisions waits on his go): the session writes `docs/records/measurements/<date>/citation-trials/<IDENT>.md` with the run's
  wall-clock minutes and tokens (the builder's and each close-out dispatch's), the sites found, those left uncited (with why), the sites
  missed (found later by a check or a review, each with what found it), the duplicates and how each was cited, and each change the run shows this
  procedure needs, read from the source notes' site list and the hand-in. A run whose figures are missing is no trial result.
  The session commits it and each procedure change apart from the hand-in (485 T32).
  - The same commit adds the trial's line to `docs/process/audits/citation-trials.md`, the figures' directory named whole and the
    trial's number the task line's own (495 T67); the session judges the trial there afterwards.
  - Pitfall: a missed site is known only after the close-out's checks and the claims triage, so the figures are written last,
    and a site found after it is added to the file with what found it.
- The record: `make procedure-close F=<feature> T=<task> FORMAT=<the last verdict file>
  TRIAGE=<the claims-triaged reply>` (485 T04) checks each, and the task's diff against the opening check's scope, and
  writes the task's row into `plan-review.json` as the plan review's verdict is written, `as: procedure`; a refusal names the
  evidence missing, with no escape. Then `make tick F=<feature> T=<task>` ticks the box the hand-in left open (485 T75), and each task its hand-in named under `ALSO=` after it (495 T73).
