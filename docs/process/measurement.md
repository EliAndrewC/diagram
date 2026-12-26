# How the project measures its own work

**Load this file when:** you measure something, read a measurement, or judge the process.

<!-- PROCESS: MEASURING_DESCRIBED_ONCE.one_document, MEASURING_DESCRIBED_ONCE.code_is_right -->
This is the one place that says how this repository measures the time, turns, tokens and tool calls its work costs: what is
counted, how the data is captured, which report answers which question, what the figures are used for, where they are known to be
weak, and how to build the same thing in another workflow. It is written for three readers: a later session of this project, the
process reviewer (the planned reviewer of the process itself, which judges whether the process is getting better or worse; until it
is built, the self-assessment runs of `docs/process/process-idents.md` do that judging), and a Claude
from outside the project that wants to build the same kind of tracking at the level of merge requests. Every fact here was read from
the code as built (feature 479 T32, 2026-12-07) and read again against it, claim by claim, by a reader that did not write it (479
T34, `docs/process/audits/measurement-doc-reading.md`); where this file and the code differ, the code is right and this file is to be fixed, and
the reference table at the end names the module and a test for each concept.

WHERE A NEW MEASUREMENT IS SAVED: with the process decision, feature or standalone task it was made for (section 7,
`docs/process/measurement/part-3.md`).

**Words this file uses.** The project's own terms, defined once here:

- **The GM**: the human who owns the project and sets its goals; his rulings are quoted verbatim below.
- **Feature, task**: work is planned by feature (a specification, a plan and a numbered task list, `tasks.md`, per feature,
  under `specs/open/features/<NNN-slug>/`). A task is one box of that list, named `<feature> T<n>`, for example `479 T32`. A task is the unit the
  time breakdown is keyed on.
- **Main session** (also the coordinating session): the Claude Code session the GM talks to. It hands tasks to builders and runs
  the landing; it rarely writes code itself.
- **Builder**: a subagent the main session dispatches to build one task, in a **pool tree** (one of a few long-lived git worktrees
  kept warm for builders). A builder ends by **handing in** its one commit (`make builder-done`).
- **Review agent**: a subagent dispatched to judge something (a plan review, a claims round, a record or pop-up check, the round
  arbiter and others; section 4 lists the kinds); its whole span is booked by its kind, never as building.
- **Page session**: a separate headless Claude session a runner script starts on a brief, outside the pool, mostly for research
  pages.
- **Landing**: taking handed-in commits through the full check (the **gate**) and on toward `main`. It runs in batches in its own tree
  (the **lane**). The checks a builder runs in its own tree are the **first tier**; the batch's full gate is the **second tier**
  (`docs/process/process-decisions.md`, "Two tiers of checking"). A **carry** applies a handed-in commit onto the batch; a **repair** or
  **fix-up** mends a batch whose gate went red.
- **Hook**: a program Claude Code runs on each tool call and each session event; this project's hooks are the guard
  (`rust/guard/`). One of them writes the event log (section 5).
- **Make target**: every action is a `make` target of the root `Makefile` or a file it includes, `scripts/make/*.mk`
  (`make task-time`, `make land` and so on); a target runs
  the gate binary, `l7r-gate` (`rust/gate/`), through `scripts/gates/l7r-gate.sh`.
- **Clone**: a working tree of the repository (the main checkout, a pool tree, the lane's tree). All of them share one git common
  directory (`/diagram/.git`), which is where the measurement records live.

## Parts

This file is split by its own headings into 4 parts, each within the 20,000-byte bar (484 T33); a section is read in the part that holds it, and the sections keep their numbers. A new line goes in its section's part, or in a new part listed here once that one would pass the bar.

- [part-1.md](measurement/part-1.md): 1. Why we measure; 2. The units; 3. Minutes versus blocking minutes; 4. Categories
- [part-2.md](measurement/part-2.md): 5. How the data is captured; 6. The reports (to Time and blocking)
- [part-3.md](measurement/part-3.md): 7. What we use them for; 8. Known limits; 9. Porting to another workflow; Reference implementations
- [part-4.md](measurement/part-4.md): 6. The reports, continued (Tokens, turns and tool calls on, moved here when part 2 neared the bar, 500 T10; targets that measure beside their own work, the shared helpers)
