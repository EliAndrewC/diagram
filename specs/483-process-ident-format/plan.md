# Implementation Plan: the process ident directory's format - one pilot ident for the GM's review, and the summary on each citation

**Branch**: none (main, in the coordinator's tree) | **Date**: 2026-12-08 | **Spec**: `spec.md` (FAITHFUL, 2026-12-08 round 2, ef9472743a; SC-001's last clause and SC-008 added with this plan, for the spec lint, judged FAITHFUL with it in the plan's round 1, 25a4d67abd)

**Input**: `spec.md`; `request.md`, whose sections the spec points to ("The overnight pilot (2026-12-08)" and "The overnight plan, as the session answered the GM's request (2026-12-08)" set this plan's reach). This plan quotes none of the GM's words; it names the spec's ids.

## Summary

Only what is done before the GM's morning review (spec FR-011): the tooling that does not depend on the new layout's final shape, then the pilot built on it, then 482's proposal written. T01 makes check-process-idents, the process-claims fingerprint, both bundles and the two agent contracts read both layouts (US3, FR-009). T02 adds the `summary` field, its citation check and the rewrite target (US2, FR-006 to FR-008). T03 restyles `COORDINATOR_ONLY_ORCHESTRATES` (US1, FR-001 to FR-005) and runs T02's target on its citation, so it lands passing both. T04 writes 482's proposal (US4, FR-010). The other 103 idents (observed 2026-12-07, method: the request's count at 22c14a227c, less the pilot), their summaries and the rewrite of `docs/process/process-idents.md` wait for the GM's review (spec Scope) and are no task here.

Amended 2026-12-09 (spec US5, FR-012 to FR-019, after the GM's review of the pilot): T06 holds the check to the revised new layout, adds
the generated references file and its target, and writes the pilot's measured self-assessment (D2 and D5 as amended, D10, D9's
ident.json part); T07, after it, revises the rest of the pilot and pilot.md (D9), and the pilot goes back to the GM for another
review, revised again on each until he says to move forward. The other 104 idents still wait (FR-001; observed 2026-12-09, method: the session's count of 105 in request.md, less the pilot).

Amended 2026-12-10 (spec US6): T11 revises the pilot again (D11).

## Technical Context

Rust: the gate's `checks` crate (`process_idents/`) and `claims` crate (`claims/process/`: `cite.rs`, `found.rs`, `bundles.rs`), tested by `make rust-test CRATE=<crate>`, `make static` and `make done`; Markdown for the agent contracts, the pilot's files and the two notes. Constraints: FR-001 (no other ident's directory changes), the 20,000-byte bar on each new file (spec Assumptions), no file read whole past its need. Single-artifact target, performance goals and bookends: N/A - no generator or engine change.

## Constitution Check

- **I, II**: N/A - no UI in this repository.
- **III, VII, VIII, IX, XII, XIX**: N/A - no pool content, in-world text, generator, map or placement changes.
- **IV. One canonical home**: PASS - the summary has one home, ident.json, which the card and every citation copy and the check holds them to (FR-007); the GM's words stay in request.md or docs/gm-rulings.md, named by feature and task (FR-015; FR-004 until 2026-12-09).
- **V. Protecting the GM's writing**: PASS - no task edits a request.md or text inside SOURCE markers; FR-005 moves nothing out of a request.md.
- **VI. Verify before reporting done**: PASS - each task section's item 9 names its measurement; `make done` for every task.
- **X. Code discipline**: PASS - T01 and T02 ship Rust: `make static` (lint, format, 100% coverage of both crates), red-green tests first; `process_idents/tests.rs` (631 lines) and `settings.rs` (708), measured 2026-12-09 (`wc -l`, the T06 tree), are not grown - new tests go in new files under `process_idents/tests/` and `claims/process/`'s tests beside them.
- **XIII. No known regressions**: PASS - before T01's first edit, `make claims-owed KIND=process` and `l7r-gate.sh check process-idents .` are run on unmodified code; with every ident old, both answer the same after T01 and T02 (D3, D5).
- **XIV. Fix defects where you find them**: PASS - each section's "Found and left?".

## Decisions

Each decision the spec leaves to the plan, with its why. Where the simpler route was taken, the decision says so.

**D1 - four tasks, tooling first.** T01 both layouts, T02 the summary after T01 (both edit `ident.rs`, and FR-007's card check asks T01's layout), T03 the pilot after both, T04 at any time. FR-011 and SC-008 put the tooling before the review; the tooling before the pilot is the coordinating session's instruction (2026-12-08), so the pilot lands passing the checks.

**D2 - the layout, read from the files (US3 scenarios 1-3).** In `ident.rs`, a directory holding `decision.md` and neither `CLAUDE.md` nor `why.md` is old (`decision.md`, `ident.json`, `history.md` required); one holding `CLAUDE.md` and `why.md` and no `decision.md` is new (`CLAUDE.md`, `ident.json`, `why.md`, `history.md` required); any other set is refused, the message naming both layouts' files. The optional files are unchanged; the refusal of an unknown file name admits `CLAUDE.md` and `why.md` only in the new layout. The plan's choice: the layout is read from the files present, no field in ident.json, so no old ident's files change.
Amended 2026-12-09 (spec FR-018, US5 scenario 10): the new layout requires `measurements/` too, holding at least one run, a
directory under `measurements/results/` (US5 scenario 11), and its
ident.json's `self_assessment` a list, a `{"none": ...}` refused; the old layout's rules are unchanged.

**D3 - the fingerprint and both bundles (US3 scenario 4).** `found::decision` becomes the ident's decision files in order: `[decision.md]` for an old ident, `[CLAUDE.md, why.md]` for a new one. The blocks are each file's, folded as decision.md's are today (`found::blocks`), chained in that order. An old ident's blocks and digests are byte-for-byte today's, so the change alone owes no claim a re-check (D5's baseline shows it). The triage bundle's section heading names the ident's files, and its removed and new blocks come from them; the judging bundle copies each of them under `idents/<IDENT>/`, beside ident.json.

**D4 - the agent contracts (FR-009).** `.claude/agents/process-drift.md` and `.claude/agents/claims-triage.md` say, where they name `decision.md`, "`decision.md` (old layout) or `CLAUDE.md` and `why.md` (new layout)", and the verdict example keeps decision.md. Nothing else in them changes.

**D5 - the summary and its check (US2 scenarios 1, 2 and 5).** `cite.rs`'s `Citation` gains the words after its names (`summary`, none where the line ends at the names), the text after ` - `, trimmed, and for HTML the text before `-->`. In `checks`, a new file `process_idents/summary.rs`: ident.json's `summary`, where present, is a string of one line, not empty, at most 120 characters (the spec's GUESS) and holding no `-->` (FR-006); every citation naming an ident with a summary names that ident alone and carries the summary word for word, or is refused with the line to paste (the citation's own comment marker, the ident, ` - `, the summary) and `make process-cite IDENT=<IDENT>` (D6); a new-layout ident with a summary has it in CLAUDE.md's first line, which the pilot writes as `# <IDENT> - <summary>` (the plan's choice: the card's heading, in the citation's form). Amended
2026-12-09 (spec US5 scenario 3, FR-018): the first line is the summary alone, a plain line with no `#` and no ident (the plan's
choice, the simpler form), and the refusal's line to paste is the summary. An ident with no summary passes as today (US2's named exception). A known risk, not a new rule: clippy's `doc_markdown` fix quotes a snake_case or CamelCase word in a Rust doc comment, so a summary holding one is broken by `make lint-fix`; the pilot's summary holds none (T03).

**D6 - the rewrite target (FR-008; the spec leaves its name to the plan).** `make process-cite IDENT=<IDENT>`, running `l7r-gate.sh check process-idents --cite <IDENT> <root>`, a mode beside `--view` and `--owed` (the plan's choice, the simpler route: the reader and the check are already there). For each citation of the ident, from `cite::read`: a line naming it alone has its words after `PROCESS:` replaced by the ident, kept bare or backticked as found, ` - ` and the summary (for HTML, then ` -->`); a line naming several has a new line inserted above it, same indent and marker, carrying the ident and its summary, and the ident taken out of the old line's list (US2 scenario 4: the first line carries the summary, the second the rest, bare). A line already right is left, so a second run changes nothing. An ident with no summary exits 2 naming the field. The root `Makefile` is HELD.

**D7 - the pilot (US1, FR-001 to FR-005).** In T03's order: the search of US1 scenario 4 (answer D's candidates and `git grep -n COORDINATOR_ONLY_ORCHESTRATES -- docs dev specs`) recorded first; the summary written in ident.json (about 80 characters, D5's risk avoided); CLAUDE.md (US1 scenario 1's sections, its size measured by `wc -c` against about 1-1.5 KB), why.md and the appended history.md entry (FR-003) written from decision.md's blocks; a quote held by no request.md or docs/gm-rulings.md entered in docs/gm-rulings.md first (FR-004); decision.md removed; `make process-cite IDENT=COORDINATOR_ONLY_ORCHESTRATES` run, which edits the HELD `rust/guard/src/guards/coordinator_hooks.rs`. The note is `specs/483-process-ident-format/pilot.md`: each block of the old decision.md and its new place (FR-002), each outside item with its size and why it was moved or pointed to (FR-005), and the new layout described, since `docs/process/process-idents.md` was then over the bar (spec Edge Cases; split since, 484 T05). `docs/process/WHO_MAY_WRITE_WHERE/decision.md` carries a row with the same opening (`git grep`, 2026-12-08); it is listed in the note and not touched (FR-001).
Superseded 2026-12-09 where D9 differs: the index, the "load when" lines, the pointers by file and heading, the appended history
entry and the no-fact-lost note.

**D8 - 482's proposal (US4, FR-010).** `specs/483-process-ident-format/coverage-sources-proposal.md`, a page or two, answering each of US4 scenario 1's questions under its own heading, from `docs/process/coverage-sources.md`'s headings and the code that reads or writes it (found by `git grep`), read in parts. Nothing it proposes is built; 482's files are not edited.

**D9 - the pilot revised (spec US5, FR-012 to FR-016, FR-019).** After D10's task, in `docs/process/COORDINATOR_ONLY_ORCHESTRATES/`
and `specs/483-process-ident-format/pilot.md`, from the 2026-12-08 pilot's files. CLAUDE.md: the summary as its first line, then
the rule, enforced by, (h), escape and trigger as now, less "A promise to do better ..." and the "Files here" index. why.md:
rewritten, not trimmed, opening with why the rule exists and why it is built as a guard of these parts; each part's reason in a
line or two, an incident named only as the reason for a choice; one origin line naming 461 T129 and the other tasks that shaped a
part (461 T148, T255, T260, 464 T84, 477 T273 among them), and 461 T148's build and 461 T92's open watch from results.md's
"Where the open parts live" named there or in history.md (US5 scenario 11); no title, preface, "Where the GM's words are", per-incident sections or
"Kept elsewhere". history.md: rewritten, its changelog entries dropped; one heading per decision, `## <the decision> (<date>,
<feature> T<n>)`, then what was weighed, the choice and why with its figures (for example 461 T129's replay, 817 calls with 110
refused, observed 2026-11-28, method: why.md; 461 T148's 4 single-file git writes and 37 merges, observed 2026-11-29, method: why.md; the GUESS values `PERMIT_SECONDS`, `ONE_LINE_COMMANDS`, `SMALL_LINES`
and `SMALL_BYTES`, each a choice taken with no figure, said so), and what would reopen it; no title and no "Append-only" line.
ident.json, done in T06 so the tree passes D2's amended refusal: `self_assessment` becomes `[{"kind": "tool", "what": "make guard-log GUARD=coordinator counts each event since
2026-11-28, recorded under measurements/results/"}]`, and its first run is written in `measurements/results/<YYYY-MM-DDTHH-MM-SSZ>/`
(US5 scenario 11, UTC), the commands as run and the counts by event, data only.
measurements/ (US5 scenarios 11 and 12), in T07: `measurements/2026-11-29/461-t92-t148/` moved by `git mv` to
`measurements/results/2026-11-29T17-29-52Z/`, its `git-writes.py` to `measurements/`; its results.md cut to the run's data, each
other block placed as scenario 11 says; history.md's run index, after its entries, a line a run with its conclusion in a clause, in place of
a `measurements.jsonl` (the pilot has none; the rollout moves the others' rows, US5 scenario 11); `measurements/CLAUDE.md`, a line
or two (the spec's GUESS, a knob) each for `git-writes.py` and `make guard-log`: what it is, the command as run, the command to run again.
pilot.md: its "The new layout" section rewritten to the revised files, and a section listing each block of the 2026-12-08 files
as kept, rewritten or cut, with a cut one's note of the GM and its place (FR-019), results.md's blocks among them, and the
measurements layout of US5 scenario 11 written once; the five "Kept elsewhere" items (observed 2026-12-09, method: why.md counted) and their
reasons stay in its outside-items section. The citation in `rust/guard/src/guards/coordinator_hooks.rs` does not change (the
summary does not). CLAUDE.md's, why.md's and history.md's byte counts before and after are given in pilot.md, as a report, not a bar.

**D10 - the references file (spec FR-017, US5 scenario 8).** `docs/process/<IDENT>/refs.json` (its name the plan's choice),
written by `make process-refs IDENT=<IDENT>`, running `l7r-gate.sh check process-idents --refs <IDENT> <root>`, a mode beside
`--view`, `--owed` and `--cite` (as D6's). It holds `citations`, from `cite::read`, each its file and citation with no line
number (the plan's choice: an edit above a citation leaves it fresh); `named_by`, each tracked file outside the directory naming
the ident (`git grep -l -w`); and `names`, each tracked path its own files name, kept where `git ls-files` holds it, and each
feature and task id, matched as `<three digits> T<digits>` (the plan's choice), each with the file naming it. Each list sorted,
no date or sha, refs.json left out of its own scan, so a second run writes the same bytes. check-process-idents assembles it so
on each run and refuses a new-layout ident whose refs.json is missing or differs, naming the make command (as `derived_quick.rs`
does). An old-layout ident needs none and the target exits 2 on one (US5 scenario 8's EXCEPTION, FR-001), or on no directory.
The root `Makefile` is HELD.

**D11 - the pilot revised to the second review (spec US6, FR-020 to FR-023; T11).** Supersedes D9's run index and why.md origin
line (D9 stands elsewhere); adds to D2's new-layout refusals and D10's lists. One task: the check first, red-green, then the pilot's files and code,
then pilot.md.
The check, a new `process_idents/rules.rs`: a new-layout CLAUDE.md's rules are its list lines opening `` - `<name>`: ``, the name
matching `[a-z][a-z0-9_]*`; a name twice, a list line opening `- (<one letter>)`, or a list line opening `` - `<name>`: `` whose
name does not match `[a-z][a-z0-9_]*`, is refused.
`git grep -n -o -E '<IDENT>\.[a-z][a-z0-9_]*'` over tracked files (as `named_by`'s) gives a new-layout ident's rule references;
one naming no rule of it, or inside its own directory but refs.json, is refused. An old-layout ident's name is not scanned (US6
scenario 7's exception). refs.json gains `rules`, each reference outside the directory as its file and `DECISION.rule`, sorted, no line.
A `PROCESS: <IDENT>.<rule>` line (US6 scenario 6) is the ident's citation to `cite::read` and D5 (its "names that ident
alone" admits it) and a rule reference as above; D6 keeps the `.<rule>`.
history.md: D9's heading; the body US6 scenarios 1 and 2's bold-labeled bullets, each run nested under Measurements.
`results/2026-11-29T17-29-52Z/` goes under "Git writes: none, some, or all of them", `results/2026-12-09T15-33-17Z/` under the guard's first entry, not yet weighed (483 T10); "Measurement runs" goes.
why.md: the guard-not-note opening, each reason that would stand unchanged in another guarded ident's why.md, every
`<feature> T<n>` id and the Origin and tests lines go; a rule is named bare.
CLAUDE.md: (a) to (h) become `spec_and_plan_writes` and, the plan's names, `code_writes`, `carries`, `other_writes`,
`log_scripts`, `unbriefed_edits`, `scratchpad_reads`, `small_doc_edits`; the clone phrases name the coordinator's tree, as do
why.md and history.md's Taken and Reopens bullets. Code: `coordinator_hooks.rs` and its modules (HELD, `make guard-edit`) write
`COORDINATOR_ONLY_ORCHESTRATES.<name>` for each letter; `make process-refs` reruns.
pilot.md: "The new layout" rewritten, a section listing each 2026-12-10 note with its change, the no-ids choice as the session's
answer for his reading, and the rollout's clone-era watch.

## Review history

- 2026-12-08, round 1: FAITHFUL.

## Task sections

<!-- plan-archive: T01 to T07 moved to plan-done.md, 2026-12-09 (feature 375 FR-044) -->
<!-- plan split into plan/ (477 T238): the open task sections that stood here are in the parts listed below, in order - read a task's by `make plan-section`, edit it in its part -->
- `plan/01-t09.md`
- `plan/02-t10.md`
<!-- the open plan's parts end here: a section below it was added since the last split -->

### T11 (the GM's second review of the pilot, 2026-12-10: 483 request.md's two 2026-12-10 sections; spec US6, D11)

- **Approach**: the check first, red-first, then the pilot's files, the guard's comments and pilot.md, as D11 orders.
  - Red on the old code (2026-12-10, `make rust-test CRATE=rust/gate/crates/checks ONLY=checks::process_idents::tests::rules`):
    4 of 5 new cases failed - the card's three refusals, the unknown-rule refusal (a `PROCESS:` line's too), the own-files
    refusal and the pass with refs.json's `rules`; the old-layout exception passed, as it should. The claims crate's case
    (`a_rule_s_citation_cites_its_decision_and_keeps_the_rule`) failed to compile on the old `Citation`, which had no `rules`.
    The plan review's aside (file names, a word boundary) added a sixth case: red on `NEW_RULE.json` and `NEW_RULE.md` read as
    rules (2 refusals), the boundary cases already held by `git grep -w`.
  - The reader (`claims`' `process/cite.rs`): a name may carry `.<rule>`, bare or backticked; `names` holds the ident, `rules`
    the `<IDENT>.<rule>` as written. So a `PROCESS: <IDENT>.<rule> - <summary>` line is a citation of the decision to every
    reader of `names` (D5's "names that ident alone" admits it), `summary.rs` pastes the rule's form, and `rewrite.rs` keeps
    `.<rule>` (D6).
  - The check (`checks`' new `process_idents/rules.rs`, asked by `ident.rs` for a new-layout ident): the card's list lines
    `` - `<name>`: ``, a name not `[a-z][a-z0-9_]*`, twice, a file's extension, or a `- (<letter>)` item refused; `git grep -I -n
    -o -w -z --untracked -E '<IDENT>\.[a-z][a-z0-9_]*'` gives the references, one naming no rule refused, one inside the ident's
    directory but refs.json refused, refs.json itself skipped (generated, held by `stale`). A reference ending in a file's
    extension (`EXTENSIONS`, 16, a GUESS) is a file's name and not read. `refs.rs` gains `rules`, each outside reference as file
    and rule, sorted, last in the file.
  - The pilot: CLAUDE.md's (a) to (h) named `spec_and_plan_writes`, `code_writes`, `carries`, `other_writes`, `log_scripts`,
    `unbriefed_edits`, `scratchpad_reads`, `small_doc_edits` (the last a list line under "Let through"); its clone phrases now
    the coordinator's tree. why.md: the guard-not-note sentence and the escapes bullet's always-true opening cut, every feature
    and task id, the Origin and tests lines cut, rules bare, "only in a clone" reworded. history.md: each entry's body bold-label
    bullets, the two runs (observed 2026-12-10, method: `ls measurements/results/`) nested under Measurements (2026-11-29 under "Git writes", 2026-12-09 under the guard's first entry,
    not yet weighed), "Measurement runs" gone; the scope entry's heading and its Reopens and the 470 T13 Taken reworded off
    "clone", its Weighed and the run line keeping theirs.
  - The code: every letter in `coordinator_hooks.rs` and its modules' comments, `tests/hooks/test-coordinator-hooks.sh`'s
    labels, `rust/guard/guide/03-guards.md`'s row and `docs/process/audits/coordinator-guard.md`'s line written in the full
    form (found by `git grep -nE "\(([a-h])\)"` over the files refs.json's `named_by` lists, the plan review's aside); three
    comments' dead path `measurements/2026-11-29/461-t92-t148/results.md` repointed to `measurements/results/2026-11-29T17-29-52Z/`.
  - pilot.md: "The new layout" rewritten, a section listing each 2026-12-10 note with its change and the no-ids choice as the
    session's answer, "The rollout" listing its steps with the clone-era watch, and T11's checks.
- **Built here**: nothing of another task.

| step | alone off: fixed and pinned | fresh block vs HEAD | pool manifests moved | the last resort |
|---|---|---|---|---|
| n/a (tooling and docs, no map) | - | - | - | - |

### T11 Approach (checklist part A)

1. **The goal, in the world.** The pilot as the GM's 2026-12-10 notes ask, back for his reading; the check holding rule names.
2. **The constraints.** FR-020 to FR-023, SC-013, SC-014, D11; FR-001 (no other ident's directory changes).
3. **Where each comes from.** G: 483 request.md, the two 2026-12-10 sections; the spec's and session's settlements as US6 names
   them; O: the red runs above.
4. **Do they describe the world here?** The search for letters over `named_by`'s files; the check over the real tree passes.
5. **The order.** After T07 (the pilot it revises); before the rollout's amendment.
6. **The exits.** Green: the six cases (observed 2026-12-10, method: `make rust-test ... ONLY=checks::process_idents::tests::rules`, 6 ran) and the crates' tests pass, `check process-idents` passes the tree. Red: what failed recorded and the task set down, a claim that it cannot be done ruled through `make arbiter-ask`.
7. **The search smell.** None.
8. **The budget.** One landing.
9. **Done, measured.** SC-013 and SC-014's greps over the pilot (pilot.md, "How it was checked"); the check's tests.
10. **Before moving a constant.** n/a.
11. **Before fitting things into room.** n/a.
12. **Before any fix.** n/a: tooling and docs; the dead measurement path in three comments is fixed here.

**Found and left?**

- `docs/process/WHO_MAY_WRITE_WHERE/decision.md` line 15 carries the coordinator guard's row with its letters (a) to (g): another
  ident's directory, which FR-001 holds until the rollout; the rollout's rewrite of that ident names them. Not a defect today
  (the old layout's letters pass, US6 scenario 7's exception), so not filed.

**Performance work?** No.

**Decided by a measurement?** No.

