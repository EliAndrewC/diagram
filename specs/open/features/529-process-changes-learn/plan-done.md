# 529-process-changes-learn - the plan's finished sections (feature 375 FR-044; no review reads this file)

<!-- plan-archive: archived 2026-12-26 -->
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

<!-- plan-archive: archived 2026-12-26 -->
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

