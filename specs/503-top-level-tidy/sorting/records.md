# `docs/records/` sorted, all but `measurements/` (T40, FR-022)

Read at 0c5200a29f on 2026-12-22. `git ls-files docs/records` without `measurements/` gives 451 files, and each stands in one line below:
253 in `review-ledger/`, 127 in `work-budget/`, 36 in `history-rewrite-301/`, 15 in `session-records/`, 3 in `timings/` and 17 at the top. The first column is a path or a glob under `docs/records/`; the second is the files it covers. The check is at the end.

"Read by" leaves out tests, `measurements/`, finished specs and `docs/records/` itself.

## Live logs and data: to `.tooling/logs/`, by T67

| file or series | files | what writes it | what reads it | verdict |
|---|---|---|---|---|
| `review-ledger/2*.md` | 252 | `make append`, `make ledger-owed WRITE=`, the page runner (`rust/gate/crates/pages/src/runner/work.rs`) | the ledger guards, `make review-census`, `ledger-owed`, calibration, the carry's row merge | live log; `merge=union` moves with it |
| `review-ledger/CLAUDE.md` | 1 | by hand | a session in the folder | moves with the ledger |
| `review-ledger-r0.json` | 1 | nothing: the rows before feature 294, classified once | `make review-census` (`rust/gate/crates/reviews/src/reviews/census.rs`) | finished but read, so kept; moves with the ledger |
| `deferred-reviews.jsonl` | 1 | `l7r-gate reviews deferred` (`owed/deferred.rs`), committed by `scripts/gates/review-gate.sh` | the same two | live log; `merge=union` moves with it. It serves the `port` switch: should T41 find that a finished trial, the log ends with it |
| `claims-section-words.jsonl` | 1 | `claims/src/claims/triage/kept.rs` | the same, its git history too (`git log -- <path>`); `push.rs`, `preflight.rs` and `comment_form/only.rs` name it | live log; `merge=union` moves with it. The reader's `git log` does not follow a rename, so after the move it must ask the old path as well |
| `claims-triage-skips.jsonl` | 1 | `make claims-triage` (`claims/src/claims/commands.rs`) | no command reads its rows; the carry merges it by record | live log |
| `claims-refingerprint.jsonl` | 1 | `make claims-refingerprint` (`claims/src/claims/reads.rs`) | no command reads its one row, of 2026-11-17 | live log, as long as the command stands |
| `guard-messages.tsv` | 1 | `make guard-messages KEY= VERDICT= BY=` | `make guard-messages`, `make hooks-test`, the carry, the brief builder | live log |
| `measurement-ruled-out.jsonl` | 1 | by hand, a row a Makefile target | `check measurement-doc` (`measurement_doc.rs`), in `make quick` and the push | a list a check reads; moves with the logs |
| `work-budget-changes.jsonl` | 1 | `make budget-set`, `budget-change`, `budget-accept`, `budget-program` (`trials/src/measure/budget_change.rs`) | no command reads its rows; `gate_write_hooks.rs` names it | live log; it holds the GM's words behind each change |

## The work-budget runs: two kept, by T67

`make work-budget WRITE=1` writes one a run (`trials/src/measure/work_budget.rs`). Four things read the folder, each the newest files by name:

- the view (`work_budget_view.rs`, `moved`): the **2** newest, to say which stages moved; with fewer than two it says none;
- `make budget-change` and `budget-accept` (`budget_change/rules.rs`): the newest;
- `make work-budget-bundle MODE=audit` (`work_budget_bundle.rs`, `keyed_run`): the newest that carries the key of the tree's code. One run of
  the 127 carries any key, the newest.

| file or series | files | verdict |
|---|---|---|
| `work-budget/20261122T092024Z-rust-bdb111b827.json` | 1 | kept: the view's older run |
| `work-budget/20261122T153417Z-rust-254f28689e.json` | 1 | kept: the newest, which every reader takes |
| `work-budget/*.json`, the other 125 | 125 | deleted: no reader opens them |

Of the 127, 12 are named in `work-budget-changes.jsonl` as the run a change was accepted on, one of those 12 kept, and features 443, 444 and
449 name some in their phase files. Those are pointers to evidence, opened by nobody; a deleted run stays in git history. A run made before T67 lands
moves the pair: T67 keeps the two newest on its day.

## The map of rewritten commits: deleted, by T69

| file or series | files | verdict |
|---|---|---|
| `history-rewrite-301.md` | 1 | deleted with its folder; T69 rewords the two messages |
| `history-rewrite-301/*.md` | 36 | deleted |

What it is: 6,972 rows, of which 3,204 commits changed their id. No program reads it. `rust/gate/crates/land_run/src/parity.rs` and
`scripts/sync-with-main.sh` name the folder in a refusal, and `cheap/tests/push_parity.rs` holds that message; the refusal's remedy, a fresh
worktree, does not need the map.

The test, a live document that gives a commit in its old form: every word of 7 to 40 hex digits in every tracked text file was looked up among
the 3,204 old ids, one that also opens a new id left out. 340 files hold 396 old ids. 338 of the files are in `specs/`, in 30
features, none with an open task in its `tasks.md`. Two are live, each in a comment that says where a page's old headings are:

- `research/questions/0029-farmhouses-minka.html`: `5d812b0b9`, which is `ba4592608` now;
- `research/questions/0059-where-the-ditch-leaves-the-brook-the-intake-and-its-weir-toshuko-and-seki.html`: `484b7eb0c`, which is `fdb93ebdc` now.

Neither old id is in the repository any more; both new ones are. T69 changes the two in the landing that deletes the map; no live document needs it then. For
the finished specs it stays in git history: `git show 0c5200a29f:docs/records/history-rewrite-301.md`, and the parts beside it. T69's messages can name that.

## One-time files

| file or series | files | what it is, and what cites it | verdict |
|---|---|---|---|
| `phase-1-close.md` | 1 | feature 449's phase 1 at its close; the string in `docs_audit.rs` and its test | deleted by T69, with the string (below) |
| `phase-2-close.md` | 1 | the same for phase 2; the string in `docs_audit.rs` | deleted by T69, with the string |
| `timings.md` | 1 | the frozen ledger of the Python engine's loops, its producer gone since feature 193; `docs/guidance/maps/migration-plan/part-2.md`, `l7r/diagram/CLAUDE.md`, `l7r/diagram/tools/CLAUDE.md` | deleted by T50: it times code that no longer exists, so no figure is in force; the three pointers go, `make audit` and `l7r-gate measure gatecost` already named beside each |
| `timings/part-*.md` | 3 | its parts | deleted with it |
| `idle-log.md` | 1 | a note on a store outside the repository; `docs/process/IDLE_SESSION_RUNS_TESTS/decision.md`, `docs/process/audits/doc-rules-waits.md`, `docs/process/iteration-loop/part-2.md` | deleted by T50, after "The four notes" below |
| `bypass-log.md` | 1 | the same; `docs/process/GUARD_ESCAPE_STATES_REASON/decision.md` | deleted by T50, the same way |
| `run-log.md` | 1 | the same; `docs/gm-rulings/part-3.md` | deleted by T50, the same way |
| `perf-log.md` | 1 | the same, and nothing writes that store now; `docs/gm-rulings/part-3.md`, `.claude/agents/round-arbiter.md`, a comment in `scripts/hooks/lib/guardlog.sh` | deleted by T69, since a script's comment sends a reader to it |
| `CLAUDE.md` | 1 | the folder's index | deleted by T69; its rule for a new measurement's home is T68's to place |

**The four notes.** They are documents, not logs: the stores are in `<git common dir>/l7r-records/`, and `rust/guard/shared/records/src/records.rs`
says in a comment that their documentation is `docs/records/`. Four things in them are still in force and go first, to one short page beside
the other instructions (proposed: `docs/instructions/run-records.md`, the folder T58 makes) or to the header of `records.rs`:

1. where the stores are, that `make audit` reads them, and that no entry is edited or deleted;
2. one file an entry, in a folder a month, because sessions that append to one shared file conflict;
3. what `permitted`, `cancelled` and `refused` mean, and that a rising count of `cancelled` says the cheap path has stopped being enough;
4. what a `make done` record carries (`first_failure_s`, `host` and the rest): the header of `runstats.rs` has it already, to be checked.

495 T79 (open) is to hold these four paths out of a lint; it needs the new place, or falls away.

**The phase closes against `specs/449-rust-codebase/measurements.json`.** Each figure was looked up under the key its page names.

- Phase 1, in the JSON: 175 and 1,045 ms (`hooks-bash`); 15.4, 19.0, 23.0 and 109 ms, 7.2 percent, 48 and 29 of 400, 40 to 54, 62 and 56 ms,
  the 52 ms bound (`t054-plain-bash`); 441 and 242 ms, 39.7 and 22.3 s, 92 runs, 8.2 and 5.0 s (`pair-hooks-suite`); 108.3, 37.9, 56.6 and 50.3 ms
  (`phase-1-other-calls`); 845, 872 and 13 files (`phase-1-python-share`); 57, 27, 27 and 3 sites (`inline-census-sites`).
- Phase 1, not as written: the summed CPU, 15.6 ms on the page. The JSON has three runs, 15.95, 15.15 and 16.0 ms, median 15.95. Both
  are far under the bound, so the JSON's is enough.
- Phase 2, in the JSON: 30.2, 22.0 and 15.1 s, and the phases' 16, 5, 4, 6 and 8 s (`done-rust-edit`, `done-rust-edit-phase2`); 1.7 s
  (`done-unchanged-after`).
- Phase 2, not in it: the "old 40 s floor", a setting of the time and no measurement. Nothing is owed for it.
- 449's FR-010 asks for each phase's timings "recorded in `dev/`". 449 still has one open task; T69 tells its closer that the JSON is now
  the one record. What else the pages hold, the Python left behind and the bugs found, is history: that Python is gone.

## The hand-over records: `session-records/c6fd72d1/`

Fifteen files of 2026-11-25. The folder's index says each is still cited by an open task or a rule; that holds for 13, by these:

| file or series | files | still cited by | verdict |
|---|---|---|---|
| `session-records/c6fd72d1/briefs/p5-sheet-write.md` | 1 | 452 T27, open | to `specs/452-building-plan-followups/`, by T50, the task's path changed |
| `session-records/c6fd72d1/cascade/p7-cascade.md` | 1 | 452 T26, open | the same |
| `session-records/c6fd72d1/gm-attributions-audit.md` | 1 | 452 T28, open; `gm-review.jsonl` of 452 | the same |
| `session-records/c6fd72d1/gm-attributions-audit/rows-*.md` | 6 | the audit above, whose rows they are | the same, as one unit with it |
| `session-records/c6fd72d1/found-triage.md` | 1 | 452 T18 and T22, open | the same |
| `session-records/c6fd72d1/found-triage-older.md` | 1 | 452 T18, T19 and T20, open | the same |
| `session-records/c6fd72d1/needed.md` | 1 | the ECHO rule: `.claude/agents/modal-triage.md` and comments in `rust/gate/crates/owed/src/record/triage/change.rs` and its tests, by bare name | the rule's evidence: to the measurements of the process decision that takes the triage, or until one is written beside `docs/process/audits/triage-text-rules.md`, whose `PAIR_RATIO` rests on it; by T69, the comments in the same landing |
| `session-records/c6fd72d1/reclassify.md` | 1 | a comment in `change.rs`, for the pairing ratio | the same, with `needed.md` |
| `session-records/c6fd72d1/cascade/impl-5.txt` | 1 | a comment in `rust/gate/crates/owed/src/record/owed/tests/noted.rs` only, which holds the words it uses | deleted by T69, the comment no longer naming it |
| `session-records/c6fd72d1/cascade/modal-research-reply-1.txt` | 1 | the same comment | the same |

`docs_audit.rs` names `docs/records/session-records/`, `measurements/` and `work-budget/` as folders it audits: those strings go with the folder, by T69.

## What a later task would miss

- T67: besides the paths above, code names the folder itself: `task_tick/src/tick/refusal.rs`, `session/src/guards/escalation_hooks/promise/unfiled.rs`,
  `tree_rules/src/guards/ledger_hooks.rs` and the `create_dir_all` in `owed/deferred.rs`.
- T67: `.gitattributes` has three lines for this folder: the ledger, the deferred reviews and the section words. The triage skips have none.
- T69: the two research pages' old commit ids, above. No task of their own is filed: this feature stands at 99 tasks, and the command
  refuses a 100th.
- Open tasks that name a path here: 417 T68, 452 T18 to T20, T22 and T26 to T28, 464 T181, 495 T79, 500 T97, 501 T50.

## The check

```sh
git ls-files docs/records | grep -v '^docs/records/measurements/' | wc -l      # 451
```

The second columns of the tables add up to the same 451, and each file matches exactly one line (the 125 being `work-budget/` less the two kept).
