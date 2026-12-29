## Every new number names its decision (2026-12-07, 479 request.md, "The GM's request"; 479 FR-012, 479 D13, 479 T06)

- **Weighed**: which numbers are settings, what one with no decision says, and what becomes of those already standing.
- **Rejected**: a setting told by a numeric type: it left out 38 durations and the knobs of the `Makefile` and the scripts.
- **Rejected**: `NAME=<number>` anywhere on a shell line: most such hits were switches and help text. Two settings are missed for it,
  both `L7R_GUARD_BUILD_SECS`.
- **Rejected**: a tool that judges a `NONE`: it has no ground but the author's word.
- **Taken**: `new_setting_cites`, `old_settings_baseline_shrinks` and `stated_value_matches_code`. The GM asked that code and decision be
  checked against each other by tools, and approved a list for existing code; the value match is the session's proposal. The list began
  with 569 settings (commit 511f8b5091). The plan had counted 634 by a search of the text (479 D13), which read constants of test modules
  and of function bodies too; the check's own reader entered neither.
- **Reopens**: a setting found by hand that chose something and that the check does not read.

## The whole number expression is the key (2026-12-07, 479 T22, 479 T25)

- **Weighed**: a setting inside a function's body read or left; a listed setting known by its first block or by its whole expression.
- **Rejected**: leaving out a function's body: a constant there is a constant, by the plan's own words.
- **Rejected**: the first block: `if cfg!(test) { 8 } else { 20_000 }` was known by its test half, so a change to 20,000 owed no marker.
- **Taken**: both read whole, and the one line that may be added when the check's reading widens.
- **Reopens**: a changed number that keeps its line.

## The new setting is refused, not the moved one (2026-12-23, 500 T46)

- **Weighed**: which setting keeps a line when several could be the one that moved.
- **Rejected**: the first in reading order: two new constants took the lines of older moved settings, and one unchanged since 2026-12-18
  was refused in their place.
- **Taken**: the longest-standing, by the commit that brought it to its file. Two that came in one commit keep reading order.
- **Reopens**: an old setting refused in a new one's place.

## An ident of its own (2026-12-25, 528 T76)

- **Weighed**: which decision owns the three rules: `SETTING_CHANGED_WITHOUT_TASK`, `DECISION_FILES_HELD_TO_FORMAT`,
  `CONCERN_NEEDS_OWN_IDENT`, or an ident of its own.
- **Rejected**: `SETTING_CHANGED_WITHOUT_TASK`: it says how a number is changed, and by whom, not that a number names its reason.
- **Rejected**: `DECISION_FILES_HELD_TO_FORMAT`: it governs how a decision's files are written; these rules bind the code, and the value
  match would stand under any format.
- **Rejected**: `CONCERN_NEEDS_OWN_IDENT`: it says which ident a setting is given, once it must name one.
- **Taken**: this ident, the three rules in it together because they rest on one definition of a setting; no behavior changed.
- **Measurements**: the first run of its self-assessment.
  - `measurements/results/2026-12-25T07-52-02Z/` - 957 settings, 541 marked and 416 listed, from 569 listed at the start; 180 values
    name a setting's place, each name still in its file.
- **Reopens**: a rule on a setting's marker that this card does not hold.

## 2026-12-28: the project's own tools are read too (F532.T23)

- **Weighed**: a first attempt: the settings of the maps' measurements were read while they stood in `rust/gate/`, and F532 moves such tools to `rust/maps/`, where `new_setting_cites` read nothing.
- **Taken**: their folders are the list `tools` of `.settings/project/names.toml`, read for settings and for refusals alike, so the check names no project's folder.
- **Rejected**: `rust/maps` written in the check: `check split-ties` lets no tool of the factory name it.
- **Reopens**: a project's tool in a folder that the list does not hold.
