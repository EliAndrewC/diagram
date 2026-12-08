# 482's questions: a proposal for `docs/process/coverage-sources.md` (483 T04, not built)

Load this file when: you are reviewing 483's pilot and deciding 482's three questions, or you are building what that decision
asks.

This is a proposal only. It was written for your review beside the pilot, and nothing in it is built (483 spec US4, FR-010). It
answers the three questions 482 left open for your direction (`specs/482-coverage-sources-format/request.md`, "Open for his
direction"). Each answer comes with the evidence it rests on. Everything was measured at `f84f1fc690` on 2026-12-08.

## What the file is today

`docs/process/coverage-sources.md` (moved from `dev/process/` by 484 T10) is 370 lines and 35,082 bytes, written by hand by 479
T02 on 2026-12-06. No tool writes it and no code reads it. Its one mention in code is a test fixture
(`rust/guard/shared/src/coordinator.rs:53`), and only the specs link to it. It mixes three kinds of content:

| section | lines | what it really is |
|---|---|---|
| "The notes' items", "Where else they are kept", "The completeness counts" | 7-61, 362-370 | a dated record of what 479 T02 did and measured once, plus the rule, kinds (a) to (f), for which lines get an item |
| "The items kept elsewhere" | 62-152 | 82 rows (`id`, `file`, `what it records`). The first two columns restate `docs/process/coverage.jsonl`; the third exists nowhere else |
| "Every matched line outside the notes..." | 153-361 | 192 rows: a pasted `perl` search, each hit judged by hand as an item id (83) or a kind left out: (c) 3, (d) 11, (e) 80, (f) 15 |

Your suspicion that it is hand-assembled and can drift is right, and it has already drifted. The ledger has 185 rows; the file's
counts say 184 and its table lists 82 of the 84 rows kept outside the notes. RN-185 was added by 479 T35 on 2026-12-07 and the
file never mentions it. RN-184 appears only in a prose line.

## 1. The format

**Proposed: split the three kinds apart. Keep by hand only what needs judgment, and derive the rest.**

- **The rule** (kinds (a) to (f): which matched lines get an item and why) is a judgment that will still hold next month. It
  moves into a short hand-kept file beside the ledger, about 3 KB, for example `docs/process/coverage-rules.md`. Once there, it
  is the one place that says what deserves a row.
- **The one-time record** (479 T02's counts, its search command, the END markers it added) is history. It moves into a dated
  measurement unit (`dev/measurements/2026-12-06/479-t02-coverage-sources/results.md`) and is never edited again. Stale numbers
  stay true in a dated record. They are false only in a file that reads as current.
- **"The items kept elsewhere"** becomes a view of the ledger. The `what it records` column is the one thing the ledger lacks.
  The fix is to add a `what` field to `coverage.jsonl` (82 rows, filled in once from today's table), so the ledger holds all
  three columns and nothing is restated.
- **"Every matched line"** becomes a search run fresh, joined with the stored judgments. The search is re-run, never pasted. Hits
  whose file and line match a ledger row's `source` and `anchor` are labeled by their item. The judgments left over (kinds (c) to
  (f), 109 rows today) are stored one line each in a small ledger of their own, keyed by file and the matched line's text rather
  than its line number, so an edit above it does not orphan it. A hit with neither an item nor a judgment is printed as
  **unjudged**. That gives the mechanical assembly you asked about: a new mention of the process reviewer anywhere shows up
  as unjudged rather than silently missing.

The table format itself, the part you called "somewhat questionable", is best settled once these are views: a view's columns
cost one line of code to change.

**The alternative** is to delete the two lists outright and keep only the rule and the record. It is cheaper, but it gives up
the unjudged check, the only part that catches a concern recorded somewhere the ledger never heard of.

## 2. A stored file, or printed on demand

**Proposed: printed on demand, nothing stored.** For example, `make coverage-sources` prints both views, and
`make coverage-sources UNJUDGED=1` prints only the hits not yet judged.

Why:

- The file is read rarely. 477 T102's measurement of the week's `.md` reading did not rank it among the costly files
  (482's request.md). A view that is read rarely gains little from being stored.
- A stored generated file needs a staleness check in the gate to stay true. The project already has that pattern:
  `docs/make-targets.html` is written by `l7r-gate make-docs` and failed by `make-docs --check` when stale. That costs a gate
  step and a regeneration on every change to the ledger, for a page almost nobody opens.
- Printed on demand, a view cannot be stale, and there is no file to exceed the 20,000-byte bar.

**Choose stored instead** if you want to browse it in GitHub or your editor without running anything. In that case, follow
`make-targets.html`'s pattern exactly: a `GENERATED BY ... DO NOT EDIT` header and a `--check` in the gate.

Either way, the unjudged hits could be a check in their own right (a new hit refused until judged). I propose leaving that out
at first. Today nothing refuses a new mention, and adding a refusal is a separate decision from the format.

## 3. Other hand-kept lists of references

**Proposed: apply one test to each list, not a blanket sweep.** For each list, ask whether it restates a machine source or a
command's output, or whether it records a judgment.

- **Restates a source or an output: derive it** (as in sections 1 and 2). `docs/make-targets.html` already does this.
- **Records a judgment: keep it by hand, but check it.** A check that every path, test name or id it cites still exists catches
  the drift without taking the writing away.

The candidates found, by counting backquoted file references and table rows in the tracked `.md` files under `docs/` and
`research/`. This is a first ranking, not an audit:

| file | bytes | path refs | table rows | which kind |
|---|---|---|---|---|
| `docs/process/coverage-sources.md` | 35,082 | 287 | 278 | this proposal |
| `docs/measurement.md`, "Reference implementations" | 9,303 of 51,864 | 87 | 60 | a judgment (concept to module to test): check that paths and tests exist |
| `docs/process/process-decisions.md` | 159,314 | 126 | 27 | a decision log, prose: not a list |
| `docs/process/process-idents.md` | 31,801 | 95 | 30 | rules, not a list; the idents themselves are already checked by `check-process-idents` |
| `docs/guards.md` | - | - | - | 481's; already split into `docs/guards/` by 481 T01 (`21ef4242a4`), not touched here |

So the only other candidate today is `docs/measurement.md`'s table, and it is the "check, don't generate" kind. I propose
that, after your direction, a single task makes the full survey across `specs/`, `.claude/agents/` and `rust/**/CLAUDE.md`
(not ranked here) with this test, and files a task for each list it finds.

## What building it would take, if you agree

Each item below is one task and nothing is started:

1. Split the file: the rule to its own file, the record to its dated unit, and the file removed.
2. Add the `what` field to the ledger, filled in from today's table, with `check-process-coverage` reading it.
3. Create the judgments ledger and `make coverage-sources`.
4. Run the survey from question 3.
