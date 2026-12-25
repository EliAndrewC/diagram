# Implementation Plan: a change to our process names its rule, learns from the attempts before it, and is looked at afterwards

**Branch**: none (each builder's own tree) | **Date**: 2026-12-25 | **Spec**: `spec.md` and its `spec/` parts, amended 2026-12-25

**Input**: `spec.md` and `request.md`. The tasks are filed, each a file of its own in `tasks/` (D9).

## Summary

A tooling task names its rule in its own file when it is filed, and one command prints what was tried before. A short block of questions on
the tooling checklist asks the rest, and the plan's reviewer searches the history before reading the answers. The block is tried on past
repeats, and only then does a tool refuse work without it. After a change lands, a tool takes three looks at the figures it named, and one
agent a day asks what nobody measured.

Apart from that, and waiting on none of it: each setting we tune gets a sheet of its own, and a tool takes the sheet's figures before and
after each new value (T09 to T11).

## What stands today (read 2026-12-25 on `staging`, 2aa6157895, and in the pool)

| task | state | what it leaves for this feature |
|---|---|---|
| S1089 | on `staging` | `make task-add` writes a type's questions into the task's file, read from the list's page as it stands |
| S1090 | being built | every type's list attached; the tool that refuses an unanswered question or one naming nothing to look up |
| S1103 | on `staging` (80a677bfd5) | a tooling task answers the approach questions marked for it, in the one page: the goal, the constraints' sources, what shows it done, what is wrong. A task with no kind tag still answers every question: the default that D3 takes out |
| S1509 | on `staging` (d8d6c490d8) | the chattiness fix, and the worked example. Its history entry does not say why the attempts before it fell short, so T02 adds that |
| S1532 | being built | the further attempt after S1509: the period goes, and the turns it hid are counted. The example names it; nothing here changes it |
| S1530 | being built | a second worked example: its own file names the rules it changes, calls itself a further attempt and says why. The example page points to it; nothing here changes it |

`make task-add` refuses a filing with no `KIND=<kind>/<domain>` already, so most of FR-001's refusal stands. What still falls back on a
default is the plan check and the findings tools file. Of 916 open task files, 69 carry no domain, in a field or in the title
(observed 2026-12-25, method: a script over the open features' and the standalone tasks' files; an earlier 206 had missed
the titles).

## Rules Check

- **The historical grounding bookends**: N/A - nothing here changes what a map asserts.
- **The GM's setting**: N/A - no name or detail of the setting is written.
- **Placed right, never repaired**: N/A - nothing is placed on a map.

## Decisions

<!-- plan's decisions split into plan/ (477 T384): the oldest decisions that stood here are in the parts listed below, in order - read one by `make plan-section T=D<n>`, amend it in its part -->
- `plan/decisions-01-d1-to-d6.md`
- `plan/decisions-02-d7-to-d10.md`
<!-- the decisions' parts end here: a decision below it was added since the last split -->

### D11 A sheet for each setting that is tuned (T09 to T11; FR-019 to FR-025)

- **The place of each** (T09): a field on the setting's row of `docs/settings/knobs.json`: `sheet`, `general`, or `never moved: <why>`. The
  three switches outside the list (`claims`, `port`, `research`) get rows of the same kind. `make tiers` prints it, and a check refuses a new
  row without one. Of the 48, six were moved since 2026-12-01 (observed 2026-12-25, method: `spec/02-settings.md`, Why), so most lines will
  say never. The two other settings records, `step-back.json` and `builder-policy.txt`, have no row there: the line of each stands in its
  entry in `docs/settings/CLAUDE.md`. The first is an on/off switch, unmoved since 2026-10-21. The second is never moved to see how it goes:
  its line says that the GM's words alone set it, as they did in December.
- **One that is moved after all** (T11). A setting whose line says it is never moved has no sheet, so its set goes through the general one
  (FR-024): it is set at once, the answer says it has no sheet, and its figures are taken. The line is no longer true, so the same commit
  changes its place to `general`. That was its first move; the second files the task for a sheet. This holds for the switches' and the
  step-back's own commands too. `builder-policy.txt` has no such command: whoever writes the GM's words into it takes the general sheet's
  figures by hand.
- **The form of a sheet** (T09): a page a setting, `docs/settings/sheets/<setting>.md`, whose table a tool reads: a figure, whether the
  setting is judged by it or it explains, its command with the span left open, and how large a difference counts. Under it, the span, the
  other settings that do affect a trial of it, each with the reason (FR-021), and the past trials. `general.md` is the fallback.
- **The first four** (T10): `builders`, `compiler-places`, `builders-light` and `research-trees`, from the reasons and figures on record. A
  trial with no figures is entered as such, never filled in afterwards. `research-trees` has only one value on record, 9 since 2026-12-24, so
  its sheet begins with that and no trial.
- **What spoils a trial** (T10; FR-021). Each of the four sheets names the settings that do affect a trial of it, with the past trial that
  shows it: this is the list the form keeps under the span. A setting that no past trial shows to matter is left off, and the sheet says what
  was looked at. The list is a starting answer, changed as trials show more.
- **What a value is judged by** (T10; FR-022). One new command prints, for a window, the tasks landed an hour in all and for each kind, and
  the time compiled tasks take from their take to their hand-in, by the pool's log. The kind is read from the task's tag, as the light
  builders' reader does: research is `docs/map`, documentation is the other work whose tree compiles nothing, and compiled is the rest.
- **The line for a squeeze** (T10). T10 takes the scatter before it sets a line: how far each figure moves from one hour to the next over
  hours in which no setting was moved. The line begins at twice that (a GUESS) and stands on the sheet, where it is changed like any figure of
  it. T10 rewords `count_recorded` with its history entry, which gives his words of 1:25 PM ET.
- **The commands of the compile sheet** (T10), for each thing the GM named. Memory, the processor and stalls: `make sampler-report`. Waits on
  the disk: `make sampler-report` too, its "io full avg60" and "io full avg300". How long builders are blocked on the compiler:
  `make sampler-report`'s slot-wait minutes a tree-hour, and `make measure-compare`'s blocking by category. How long tasks take:
  `make task-time`. How long promotions take: `make tier-counts`, hand-in to `develop` and `develop` to `main`. One gap is left: T10 finds out
  whether the waits count a build that has started and then waits for a compiler place; if no command prints that, T10 adds it.
- **What limits the documentation places** (T10). His view is memory; the reason on record for the last set, 25 to 15, is that at 20 "the
  writers took a third of the processor, load 114". The sampler's samples of the hours at 9, 17, 25 and 15 places are compared first: memory
  in use, memory stall, processor stall, tasks landed. If they do not settle it, one trial is run with nothing else moved. The builder asks
  the session for that set, since only its tree can make it.
- **What the light and the research places take from compiled work** (T10): the processor and the memory their sessions use at each count, on
  both sheets. `make sampler-report` gives them for the whole container; where no command gives them for those trees apart, T10 adds it.
- **The tool** (T11): `make tiers SET=` and `make builders-set` write the value first, then start the sheet's commands over the span before as
  a process of their own. The watchdog starts those of after when the span has passed. Both are kept beside the sheet and in one line of its
  trials. `FIRST=` on either command names the kinds put first for now; left out, none is, and the answer says so. The look judges by it
  (FR-022), prints the split each time, and tells the session once of a judging figure that got worse by what counts, or of a squeeze nobody
  asked for. The trial's line keeps `FIRST=`, the values the other settings with sheets stood at, and each set made within the span. With the
  general sheet the answer says "this setting has no sheet", and the second such set files a task for one.
- **A set while a trial runs** (T11; FR-023). The value is written first, as always. Then the command prints each trial then running on
  another setting, with its sheet's starting answer, and how to answer:
  `make trials SET=<setting> CHANGE=<setting> IS=<spoils or goes-on> WHY="<reason>"`, which with no arguments lists the trials. `goes-on`
  without a reason is refused, the answer alone and never the set. The answer can be given until the look. Where none is, the starting answer
  stands and the trial's line says that nobody answered. A spoiled trial still gets its look and keeps its figures, marked not judged, and
  tells nobody. The look prints every change inside its span with its answer. A setting set again during its own trial ends that trial.
- CHOICE: a set is never refused, and the tool never sets a value back. CHOICE: with no answer the sheet's own stands. CHOICE: sheets before
  the tool, since the session can use a sheet by hand on the day it lands. The modes he describes are not built: each trial's line keeps what
  a set of values for one would be made from.
- Its figures as a process change: it works - trials with both sets of figures, of the sets made (line: 9 in 10, a GUESS; before: none, as
  nothing took them); it broke nothing else - the time a set takes (line: 5 seconds, a GUESS); it was used - sets through a sheet (line: ten
  by the third look). The first could look good while values still go back on a kill alone, so SC-012 is read beside it, or while a squeeze is
  entered as a gain, so SC-014 is too.

## Which task carries which requirement

| task | requirements | what waits on it |
|---|---|---|
| T01 | FR-004, FR-005, FR-006 | T02 to T08 |
| T02 | FR-001, FR-002, FR-003, FR-007, FR-010 (the hand-edit checklist's lines), FR-011, FR-015 | the reviewer needs a block to judge |
| T03 | FR-009, FR-010 (work with no plan review; the hand fix's answers kept) | the trial tries it |
| T04 | FR-016 | nothing is refused before it passes |
| T05 | FR-004 and FR-008 refused, the counts of FR-017 and FR-018 | the looks use its check |
| T06 | FR-011's figures as a trigger, FR-012, FR-013, FR-010 (a hand fix's looks) | the agent runs read its looks |
| T07 | FR-014, FR-010 (the hand fix judged at its first look) | the feature's own figures |
| T08 | FR-017, FR-018 (the reading and the recommendation) | the feature's close |
| T09 | FR-019, FR-020, FR-021 (the form), FR-024 (the general sheet) | T10 |
| T10 | FR-021, FR-022, FR-025 | T11 needs a sheet to run |
| T11 | FR-023, FR-024 (the word, the task for a sheet) | the feature's close |

### T09 repair r721 (snapshot check-4025 red in rust/guard/shared/lane_facts test: one setting had no place)

- **Approach**: T09 is handed in again as it stood, on a base where the row `docs-apart-min` of `docs/settings/knobs.json` says `general`.
  **The cause**: S1539 added that setting to the list and T09 the test that every row has a place, each green in its own tree; the snapshot
  was the first tree to hold both. The test was right: it named the one row with no place, and how to mend it.
  **The fix**: the row's place, `general`, put on staging by 84c0e94ccc after the snapshot was cut, and kept here. It is `general` and not
  `never moved` because its value is a GUESS nobody has tried, so it may well move. The count in the history entry of
  `SETTING_CHANGED_WITHOUT_TASK` follows: 52 rows, 14 of them `general` (observed 2026-12-25, method: `jq` over the list).
  **Every other site**: no other row lacks a place, and no builder's tree holds a setting this list does not (observed 2026-12-25, method:
  `jq` over the list here and over the list of each tree in `.worktrees`). A setting added after this lands meets the test in its own tree.
  **Its test**: `every_setting_has_its_place_and_every_sheet_its_setting`, the red one, unchanged.

Questions taken out: Check - the repair changes no check; T09's answers stand in `tasks/closed/F529.T09.md`, handed in with it.
Questions taken out: Rule text - the repair changes no rule; T09's answers stand in `tasks/closed/F529.T09.md`, handed in with it.

### T09 Approach (repair r721, checklist part A)

1. **The goal, in the world.** Whoever adds or moves a setting is told what its value is judged by, for every setting there is, and the
   promotion to develop is no longer held by the one that had no place.
2. **The constraints.** The test is not weakened, no value moves, and T09's work comes back whole.
3. **Where each comes from.** O: the gate's output, `check-4025.log`, and the commits 26c2442500 (T09) and c03d1652d9 (S1539). The
   constraint on the test is T09's own rule, `placed_when_added`.
4. **Do they describe the world here?** Yes: every row of the list in this tree has a place.
5. **The order.** Before 529 T10, which writes the first sheets and turns their rows to `sheet`.
6. **The exits.** Green: the crate's tests pass and T09 is handed in. Red: what failed recorded and the task set down, a claim that it
   cannot be done ruled through `make arbiter-ask`.
7. **The search smell.** None.
8. **The budget.** One hand-in.
9. **Done, measured.** `make builder-checks CRATE="rust/guard/shared/lane_facts"` green, the red test in it.
10. **Before moving a constant.** n/a: no value moves.
11. **Before fitting things into room.** n/a.
12. **Before any fix.** The defect: the snapshot was red and T09 was taken off staging.

**Found and left?** none

**Performance work?** no

**Decided by a measurement?** no
