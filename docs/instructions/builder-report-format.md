# The builder's report format

Load this file when: you are a builder at your stop point, about to write your report file and final message; or you are changing what a builder reports.

Adopted 2026-11-26 on the GM's pre-approval (a fixed short report format, adopted if shorter with nothing lost;
`docs/process/process-decisions.md`, "The builders' report has a fixed format"). Measured on 38 builder reports of 2026-11-25/26: fourteen
re-expressed in it came out at 55% to 98% of their length with no item the coordinating session went on to use lost
(`docs/process/BUILDER_REPORT_FIXED_FORMAT/measurements/2026-11-26/report-format/m14r-results.md`). It lives in its own file, read once at
the stop point: pasted into every brief it would cost about half of what it saves.

<!-- PROCESS: BUILDER_REPORT_FIXED_FORMAT.headline_only -->
THE REPORT IS A FILE, THE FINAL MESSAGE ITS HEADLINE (464 T104; the GM 2026-11-30: "I still see a ton of chatter in this main
session, even though it's supposed to be for orchestration, with most of the stuff I'm seeing happening in subagents. Why is
that?"). On 2026-11-30 each of 30+ builder reports was 40-80 lines, read and relayed in the coordinating session and re-read on its
every later turn - its largest share of tokens. So the full report below is WRITTEN, with the Write tool, to the file your block's
REPORT line names: `<git common dir>/l7r-reports/<feature>-<task>.md` (a bundle's first task, a lane repair's id after it, `486-T12-r526.md`, 477 T543; the common dir is
`git -C <tree> rev-parse --path-format=absolute --git-common-dir`, `/diagram`'s `.git` that every worktree shares, beside
`l7r-handoffs/`; the context cap's exit and its wrap-up band let that Write through as they do the handoff's). Write it after the hand-in, so STATE carries its outcome.
Your FINAL MESSAGE is then these three lines and nothing else:

    STATE: <the task>; STOP POINT met | NOT met: <what is open> | stopped before building: <why>; handed in: <the done ref> <its commit> | refused: <first reason> | conflict: <paths> | nothing staged or committed
    FOR THE SESSION: <the one thing the session must do, decide or know now> | nothing owed
    REPORT: <the report file's absolute path>

<!-- PROCESS: BUILDER_STOPS_READY_TO_LAND.escapes_apart -->
FOR THE SESSION in the headline is the most urgent line of the file's field, the rest counted there (`+2 more in the report`); the
session reads the file only where the headline flags a need. An escape a guard reads in the final message (`STOP_OK=`,
`BACKGROUND_STOP_OK=`) goes after the three lines. A builder past the context cap writes its handoff instead, and its REPORT line
names the handoff.

<!-- PROCESS: BUILDER_REPORT_FIXED_FORMAT.small_change_three_lines -->
A SMALL CHANGE, under ten code lines, is reported in THREE LINES, the file holding these and nothing else (S1839), each field as it is described
below: `STATE:`, `NOT BUILT:` (with what you found and filed, by id) and `FOR THE SESSION:`. The final message is the headline above.

<!-- PROCESS: BUILDER_REPORT_FIXED_FORMAT.fields_fixed -->
<!-- PROCESS: BUILDER_REPORT_FIXED_FORMAT.caps_held -->
<!-- PROCESS: BUILDER_REPORT_FIXED_FORMAT.unbuilt_named -->
<!-- PROCESS: TESTS_WRITTEN_WITH_CODE.unseen_fault_shown_first -->
The file of any other work, in this FIXED FORMAT (agenda item 14, measured 2026-11-26 on 38 reports) - these fields, this order, a field with nothing to say written `none`:
 STATE: one line - the task and what it now does; `STOP POINT met` | `NOT met: <what is open>` | `stopped before building: <why>`; the tree; a `stopped before building` for any reason but `already built` holds the task off the run list (499 T73, the lane crate's `dispatch/run/early.rs`) until the time it names as `not before <YYYY-MM-DDTHH:MMZ>` or the task or lane repair it names as `until <feature> T<n> lands` or `until r<n> lands`, else for four hours - write whichever is so in this line; work built that can only go on once others land says `NOT met: <what is open>, until S128, 502 T26 and r673 land` (or `not before <time>`), in those words: it is held off in its tree and a fresh builder briefed there once the last has landed, so leave a notes file (`common-end.md`); where less than a landing would let it go on, give the time to look again; any other `NOT met` is briefed again at once (S1610); the hand-in's outcome if your block says HAND IN (`handed in: <the done ref> <its commit>` | `refused: <each reason, verbatim>` | `conflict: <the paths>`), else "nothing staged or committed"; the handoff file's absolute path if you wrote one.
 BUILT: at most 8 bullets of at most 400 characters - the cause as proved, the rule as built, each deviation from the brief with its reason, each defect fixed in passing. A figure the session will repeat to the GM is given; what the plan section says at length is not repeated.
 NOT BUILT: each part of the task line (its clauses, as the line splits them) this hand-in did not build, one line a part - `<the part>: filed as T<n>` (its own or another task's that holds it) or `<the part>: dropped - <why>` - or `none` where every part was built. A part explained in the plan section or a test file is still named here: the session reads the report, not those. WHY (494 T42): 489 T92 ruled 112 parts of 40 landed code tasks (`docs/process/BUILDER_REPORT_FIXED_FORMAT/measurements/2026-12-18/489-t92-left-undone/results.md`): 5 of 40 reports were silent on a part not built, 7 of the 8 such parts explained only in the plan section or a test file and 1 nowhere, one costing a duplicate task (477 T645). With this field 2 of 40 were silent, so no gate at the hand-in asks for it (499 T63).
 MEASURED: each figure the brief asked for, one line, with its unit. Of the tables the brief asks for, the first whole (zero rows and repeated columns dropped); every other table, and any output over 40 lines, as its scratch file's path and its five largest rows.
 RED-FIRST: what was shown red and how, one line a test or suite - `<name>: <n> passed, <m> failed on the old code; <n'> passed after` - or `none` (a red is owed only by a bug fix whose fault you had not seen happen, `builder/common.md`).
 CHECKS: one line - `make builder-checks` (the first tier) GREEN or RED, its wall seconds, the number of runs; then one line for each exception ONLY: a red, a red reported apart, an escape taken (its name), a check not run. A check the STOP POINT lists that simply passed is not listed.
 PLAN REVIEW: `CLEAR | BLOCKED | accept (arbiter)`, the round, the decisions counted; every open objection in full with the fix it asks for; one line for each earlier round (what it blocked on) and for each note left unedited to keep the verdict.
 CLAIMS: `none owed, none touched`, or the keys touched or restated, what `make claims-owed` lists, and the bundle's path.
 COMMIT: handed in, `make builder-done`'s next-dispatch line as it printed it, and nothing else; otherwise the tree; each NEW (untracked) file or directory by path; `modified: <n> tracked files` (not listed: `git add -u` takes them); a file to leave out, with why; words the commit message must carry.
 FOR THE SESSION: one line for each thing the session must do, decide or know that no other field says, each line an item of its own. An item that asks NO act of it - a fact, a warning, another task partly built, a feature at its cap - opens `NOTE:` (`NOTE: 527 T29's part 4 is built here`): notes alone wake no one and stand in this file alone (S1509), so what must be acted on is no note. A STEP THE RUNNER TAKES opens `RUNNER:` and is these words and nothing else, one step an item: `RUNNER: make tick F=<feature> T=<task> NOTE="<what was verified>"`, `RUNNER: make builder-tree-release T=<task> F=<feature>` (a tree still held once you end) or, from a light tree whose task needs code and which holds nothing or documents alone, `RUNNER: a Rust builder takes it`; it is done at your end and wakes no one unless it fails (S1509). A light task `make builder-done` turned back needs none. Any other item wakes the session, so open with the act: a command to run after the landing, a section not to edit again, words to confirm, a friction for the parallel-work notes, a note addressed to it. A task built inside yours is none of these: the hand-in ticked it (494 T79). No cap.
 CANDIDATES: one line for each thing you found and left, which YOU FILED from your tree (`make task-add F=<feature> TITLE="..."`, 451 T289: its id is one no other worktree of the repository can take) - `filed: <its id>` (`T<n>` of your feature, or `S<n>`, a standalone task), then its title with its paths and figures. One the command refused is `NOT filed: <its refusal>`, then the title. No cap.
<!-- PROCESS: BUILDER_REPORT_FIXED_FORMAT.unused_left_out -->
<!-- PROCESS: DEFECTS_FIXED_WHERE_FOUND.end_named -->
No other section in the file: no "how to test", no list of modified paths, no passing check, no restatement of the plan section.
