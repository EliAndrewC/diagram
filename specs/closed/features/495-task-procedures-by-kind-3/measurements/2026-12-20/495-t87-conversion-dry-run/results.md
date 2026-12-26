# The conversion's tools run over every unconverted decision at once (495 T87, 2026-12-20)

The question: which faults of the process-decision conversion's own tools are still to be met, so they are mended together and not one
a trial (495 T87's line). Source `9462e9d02d`, its 88 old-layout decisions, all of them (the line says 87; this tree's base holds 88);
the project's own checks as built from that commit.

## How

`dry_run.py <repository> <scratch dir> <out.jsonl> [IDENT ...] [TOGETHER]` makes three shared clones under the scratch directory and, for
each decision, writes a mechanical conversion there: the new layout's files with two made-up rules, a rule citation above each citation
the decision has and in each file its `ident.json` names, and one `Asserts` line a test. It then asks the built tools:
`check process-idents` (with `--refs`, `--prune`, `--history-gaps`), `file-scale`, `md-size`, `house-style-delta`, `comment-form`, the
close-out's scope check (`plan procedure-close`, the reading the hand-in shares) and the light hand-in's rule (`rust comments`).
`report.py` groups the rows; `out.txt` is its output. Nothing in the repository was changed and no agent read a decision.

    python3 dry_run.py <repository> <scratch> <scratch>/rows.jsonl
    python3 report.py <scratch>/rows.jsonl [<a later run's rows> ...] > out.txt

Two runs: the first gave the 80 decisions whose `enforcement` is a list (26.7 min of wall clock, three at a time); the second, after a
fault of the script was mended, the 8 whose `enforcement` is `{"none": ...}`, 12 of the first run's again with the probes of the first
two causes below, and the two last stages (8.1 min).

## What was found

| cause | decisions it would stop | filed |
|---|---|---|
| a hook suite's case under no section heading: its `Asserts` line is not read, and the refusal does not say why | 7 (175 cases) | T90, new |
| a path to the deleted `decision.md`, in code or in a file that does not cite the ident: the scope refuses its edit | 4 (11 refusals) | T91, new |
| a `#` comment in a `.toml` file: the scope takes it, the light hand-in reads it as code | 2, where they cite `rust/guard/Cargo.toml` | T92, new |
| the form a test names its rule in, said nowhere | up to 69, those with tests (3,287 tests in 169 files) | T80, open at the run |
| the push suites' seed, whose lists go stale | up to 9, those copied into it today | T85, open at the run |

The three new causes reach 13 different decisions, none two of them. The other 75 met no new fault.

- T90, confirmed by hand on `SESSION_WRITES_IN_OWN_TREE`: 70 cases of `test-main-tree-hooks.sh` unstated with the line right above the
  first case, none once a `# --- ` heading stood over it. Until it is mended, that heading (a comment, so in scope) is the way round.
- T91: `FILE_LINE_CAP`, `HISTORY_NEVER_REWRITTEN`, `MEASURED_MAX_BUILDERS`, `PUSH_NEEDS_GREEN_GATE`. No check asked refuses the dead path,
  so a conversion leaves it unseen: `pre_review.rs` line 2 names `BUILDER_PRE_REVIEW/decision.md`, gone already.
- T85: the nine are `AGENT_STALL_REPORTED`, `FINISHED_RUN_REPORTED`, `GUARD_FIRINGS_LOGGED`, `LANDING_TAKES_FINISHED_WORK`,
  `SPEC_REVIEWED_BEFORE_BUILD`, `SPEC_VERDICT_READ_ONCE`, `SYNC_IN_LOCK_BOUNDED`, `UNLANDED_WORK_BACKED_UP` and
  `UNRELATED_HISTORY_REFUSED`, those cited under `scripts/`. One fails only if its files name a directory a case makes later
  (`docs/records`, as T85 saw). Two name `specs`, as five converted decisions in the seed do; the suites themselves were not run. A
  conversion that adds a citation under `scripts/` joins the nine.

## What held

- The scope check passed all 100 citations, a rule's written above the old one or in its place; the light hand-in passed the files with
  the line above. Each stands on a line of its own: 88 in `.rs`, 10 in `.sh`, 1 in the `Makefile`, 1 in `.md`.
- The line and byte limits, the house style and the comment form held with a line added above each citation. A conversion adding more
  lines may still pass a limit.
- All 88 converted in one tree: `process-coverage`, `research-pointers`, `gm-attributions`, `stale-dirs`, `measurement-doc` and
  `procedures` clean.
- Work for the converting builder, not a fault: 4 decisions hold 5 values with a null `measurement` whose comment says measured, and the
  refusal says what to do. The `.json` and `.txt` files the decisions name take no citation, as `conversion-sites.md` says of `.json`.

## What it does not show

- Faults of the close-out (T84's kind), of the claims triage and its records (497 T73) and of the plan steps: they need an agent's reply.
- Faults met only by a real conversion's words, or at sites a builder finds by reading. One citation was tried in up to three files of
  each kind the decisions name.
- `staging` moved on during the run; the figures are `9462e9d02d`'s.
