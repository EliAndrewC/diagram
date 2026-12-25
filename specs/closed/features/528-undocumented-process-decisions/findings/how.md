# How a findings group is documented

Load this file when: your task names a group of this folder, `<GROUP>.jsonl`.

A group is what the survey of 2026-12-24 found of one subject, a finding a line: what holds now (`states`), why, who ruled it, its source, the
sites that carry it, what they cite today. Several readers often found one rule: their lines are one rule, in the truest words. Every field is a
reader's claim, read quickly: the code and the source are the fact.

1. Open each site and each source. Write what the code does TODAY. A reason is taken from a source you opened; where none holds one, the file says
   it is not recorded. Never supply one. The GM's words are named, never quoted, in an ident's files.
2. Place each rule by `docs/process/placement-checklist.md`. The group's name is the survey's proposal: a rule that fits a standing ident goes
   there, and a better name may be taken for a new one. A group named for a standing ident is that ident's card brought up to date. Search the
   other groups' names here first: a rule that belongs to another group's ident is left to it, its outcome saying so.
3. Write or change the ident's folder by `docs/process/process-format.md`. A model of a new one: `docs/process/SESSION_STEPS_BACK_HOURLY/`.
   A rule is what someone changing the code would need to know was chosen. A number that carries such a choice is a rule, measured or not; a
   detail or a number that chooses nothing about the work is ruled out, with that as the reason.
4. Cite each rule where it is carried, in comments and documents alone, in place of a `GUESS` or `NONE` it answers. A test of the rule names it.
   A finding marked `RECITE` owes the citation alone, once the card is seen to state the figure.
5. No tool's behavior changes. Code that does not do what was decided: the card keeps the rule, `why.md` says where the code falls short, and the
   fault is filed as a task of its own.
6. Give every line of your group file an `outcome`: the `<IDENT>.<rule>` that documents it, or `ruled out: <why>`. The group file is the record
   the feature is judged on, so no line is left without one, and no other group's file is touched.

## The span, and what no reader was given

The survey ran from 52f3a7c222 to 3379d5f11d, `develop`'s tip when its slices were cut on 2026-12-24. Counted 2026-12-25 by commit: 14,756 in
the span, 4,180 of them merges, never listed. Of the other 10,576 a reader was given 3,773. Left out were 3,674 that touch only specs,
records or research, 5 with no file, and 3,124 whose subject looked like a machine's. That last filter was too wide: 99 commits opening
"lane" change other files and 63 `chore: tiers` commits change settings. Standalone S88 took up
both on 2026-12-25: every subject and file list, the messages and code of those that change what a tool does, the non-test lines of the
fix-ups' diffs, and each setting's message and the value it changed. Its findings are
`LANE_AND_SETTINGS_GAP.jsonl`, which is no ident's name.
