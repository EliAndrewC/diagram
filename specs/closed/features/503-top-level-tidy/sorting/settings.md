# The settings, lists and templates sorted (T41; FR-023, FR-024, FR-026)

Load this file when: you are building T52, T70 or T71, or checking a verdict on a setting, a list or a template.

Read at staging 3af665a417 on 2026-12-22 by `git grep` and `git show`; none of the files judged, nor `tiers.rs`, had changed at 2eac7ee375, where
the reasons were copied. "Read by" leaves out tests. 16 files of `docs/settings/` (its `CLAUDE.md` and FR-024's 15), 17 switches,
5 files elsewhere, 5 templates, 15 untracked names in `/diagram/.tooling/`.

## The 17 switches of `docs/settings/switches.json`

Three axes are read by `ci/src/ci/switches.rs` (`make switches`; `research` through `rust/guard/shared/lane/src/switches.rs`, `port` also by
`core/src/cohort.rs`); fourteen are knobs of `rust/guard/shared/lane/src/tiers.rs` (`KNOBS`, 27 in all: the other 13 are not in the file and stand at
their defaults). Written by `make claims-*`, `make port-*`, `make research-*`, `make tiers SET=`, `make tiers-staged`, `make tiers-origin`, `make builders-set`.

Totals: 4 live at the default (leave the file), 5 live and different (go to `.settings/`), 8 finished (the switch and its other way go).

| switch | value | default | finished? | where why, author, date go | its `why`, whole, and date |
|---|---|---|---|---|---|
| claims | report | report | live: holds until the open claims are closed | history of `RESEARCH_CLAIMS_CHECKED` | the GM 2026-10-28: until we have closed out all of the open claims, basically ignore claims so long as they are properly marked and show up in the claims report (feature 445) (2026-10-28) |
| port | rust-only | rust-only | LIVE, not finished: 444 FR-023 throws it back when the last stage is Rust, and 444's stage tasks (T27 to T33) are open; `PORT_DEFERRED_REVIEWS_RECORDED` owes 33 rows of set-aside reviews then. The other way cannot pass today (`make cohort-landing` refuses) | history of `PORT_DEFERRED_REVIEWS_RECORDED` | the GM 2026-11-07 (feature 444 amendment 8): the Rust stages iterated alone until the last stage is Rust (2026-11-07) |
| research | open | open | live | history of `RESEARCH_WAITS_ON_SWITCH`; his words to a dated rulings file | the GM 2026-11-25: We can also handle those open research tasks overnight as well, whenever it is convenient. (2026-11-26) |
| hand-in-base | staged | origin | finished: the three branches are how work lands, never set back since 2026-11-28 | `docs/process/audits/hand-in-base.md`; rulings file | the GM 2026-11-28: one measured task handed in onto staging before anything moves toward develop (2026-11-29; set by Eli Courtwright, 2026-11-29T00:07:46Z, the evening of the 28th in New York) |
| start-base | develop | origin | finished, with it (since 2026-11-29) | `docs/process/audits/start-base.md`; rulings file | the GM 2026-11-29: build 464 overnight, then a dozen through the three tiers - 464 T01-T29 built, the full gate on staging's tip green but for T28's lint, which the first batch's fix-up takes (2026-11-29) |
| builders | 9 | 4 | live, changed often | `.settings/` | the GM, 2026-12-22 ~2:32 PM ET: nine builders, nine research sessions, nine documentation tasks, scaled back where it is too much; the memory cap at 12 GiB for some hours (2026-12-22) |
| lane-dispatch | runner | session | finished: 468 T95 read 15 review passes and 7 fix-ups started by the runner, all good | no decision found; rulings file | 468 T87 live trial, brought forward by the GM 2026-12-03 ('Yeah, doing that trial early seems good') (2026-12-03) |
| slot-wait-report-only | on | off | finished: made for the 5-builder trial (a day or 30 tasks, 2026-12-04). NO recorded result of that trial was found; the count has since gone to 9 | `audits/builder-count-auto/part-1.md` | 470 T106, for the GM's 5-builder trial (2026-12-04: 'Yes please start the trial'), judged on task throughput alone - slot waits and step-downs reported, not deciding (docs/process/process-decisions.md); the sampler stepped 5 to 4 on slot waits at 12:55:47Z (2026-12-04) |
| host-io-report-only | on | off | finished: decided from 470 T118's measurement | the same, and `process-decisions/part-10.md` | 470 T119, from 470 T118's measurement (docs/records/measurements/2026-12-04/470-t118-host-io-line/): the host io line predicts no slower builder and a step-down does not lower it - the io is this container's lane gate and tier; the GM 2026-12-05 asked builders back up unless the disk line was a real and important number (docs/process/process-decisions.md) (2026-12-05) |
| hand-in-ref | branch | done-ref | finished: 463 step 9; the other way is only a rollback | `audits/builder-done.md` | 463 step 9: B1, B2 and B3 landed (T158, T161, T162), E1a's world at branch landed (T163, lane-189) (2026-12-05) |
| check-tier-checks | rust-changed | rust-changed lint-changed hooks-changed | live. A HOLD: hooks are not run at promotion until 501 T01 lands (on staging 2026-12-22 16:39Z, not yet on develop or main). Before it: `rust-changed hooks-changed`, with a measured why of 2026-12-05 that the hold overwrote: `git show 5e4e6f5309^:docs/settings/switches.json`. That why must be kept too: it stands whole under the table | `.settings/`, or the default moved to `rust-changed hooks-changed` once the hold ends | ask:check-3479-frozen: hooks reds environmental, held until 501 T01 lands (2026-12-21) |
| land-tier-checks | fixup-partial | full | finished: the GM's ruling of 2026-12-05, measured over 6 batches by 468 T252, "the knob stays" | `audits/land-tier-checks.md`, `process-decisions/part-9.md` | the GM 2026-12-05, Validation re-runs only what the fix-up touched (468 T203) (2026-12-05) |
| review-tier | builder | develop-to-main | live trial: check-ins 492 T07 and T08 open | `.settings/` | 477 T290, the builder pre-review trial on the GM's proposal of 2026-12-09 (477 request.md): each builder's plan reviewed before it hands in, measured against 477 T289's baseline at 2 days or 25 landings and 7 days or 100 (docs/process/BUILDER_PRE_REVIEW) (2026-12-09) |
| run-dispatch | runner | session | finished: 477 T459 measured 1.5 wakes a task against 3.6, "so the knob stays" | `POOL_TREES_KEPT_BUSY.runner_dispatches`, `audits/run-dispatch.md` | 477 T416, T419 and T420 on develop - the GM, RN-191: builders started from the run list are the runner's, not the session's (2026-12-13) |
| map-work | off | on | live: on again when map work resumes | `.settings/` | 477 T697, the GM 2026-12-16 (F489/request.md): 'we know for a fact that we are not working on our mapping right now ... I think that we could still turn off all compilation and all tests and all of that stuff, like our, our static checks and whatnot, for the mapping code' - 'This would not be a long-term thing because once we nail our process down, then of course we will want to turn all of this back on' (2026-12-17) |
| validation | on | on | live; no decision covers it | a comment beside the default in `tiers.rs` | the GM 2026-12-18: turn the validation queue back on - less competing for RAM, CPU and disk, and overnight validation shakes out follow-ups (2026-12-18) |
| session-restart | on | off | live: one restart by the runner went right (2026-12-20), and the GM turned it off and on for his own use that day | `.settings/` | the GM, 2026-12-20, knowing a restart closes an attached terminal: 'I want to use this as an opportunity to test the process' (2026-12-20) |

All 17 entries have the same author, Eli Courtwright; the date in the last column is the entry's own.

The reason `check-tier-checks` had for `rust-changed hooks-changed`, which the hold wrote over (Eli Courtwright, 2026-12-05): the GM's question 2026-12-05: lint-changed at promotion is report-only (464 T153) yet runs in sequence before develop moves - 955 s of 8,339 s over check-1101..1202 (11.5%, p90 23.8 s), 8 reported reds all mended later by the validation batch's lint fix-up (7 batches); blocking minutes with no benefit, the audit's own reopen condition (docs/process/audits/check-tier-checks.md)

**His words, and where they stand already.** Searched by `git grep -F` on a phrase of each, over every `request.md`, `request/` part and
rulings file. A passage broken across a line could be missed, so T70 looks once more before it writes a rulings file.

- Held: `claims` (445's `request.md`), `map-work` (477's `request.md`, 489's `request/`), `slot-wait-report-only` (this feature's
  `rulings-2026-12-04.md`), `step-back.json` (405); of the policy file, `perf` (451), `bugfix` (461), `measurement` (477), `491 first` (491)
  and `500 first` (501).
- In the setting alone, so lost unless the move copies them: `lane-dispatch`, `session-restart`, and the "separate medians for warm and
  cold" of `ratchets.json`.
- `research`: else only in 449's `port-talk-handoff.md`, in no request.
- `hand-in-base`, `start-base`, `builders`, `validation`: given as the GM's, with nothing to say whether as his words or a paraphrase, and
  found in no request. Copy them whole.

For T70: `hand-in-base` stands in 133 files under rust/, tests/, scripts/ and the Makefile, `run-dispatch` in 47, `start-base` in 36, `lane-dispatch` in 31,
`hand-in-ref` in 18, `land-tier-checks` in 11, the two report-only ones in 5 each. Fixtures without the file read the default `origin`. Shell reads the JSON too:
`scripts/hooks/lib/tool-source.sh`, `scripts/sync-with-main.sh`, the Makefile's `builder-done` (`jq`). Path strings also stand in `guard_files.rs`,
`guard_file_hooks.rs` and `make_only_hooks.rs`.

## The other files of `docs/settings/` (16 with `CLAUDE.md`)

| file | read by | written by | verdict |
|---|---|---|---|
| CLAUDE.md | a session in the folder | hand | goes with the folder; its lines to the new homes' indexes |
| switches.json | above | above | setting: T70 |
| builder-policy.txt | `queue/.../policy.rs`, for every brief and pick | hand, on the GM's words | setting. Its three `class` lines say the default of `policy.rs` again, in its order, so by FR-023 only `500 first` and `491 first` go to `.settings/` (both features have open tasks); the class notes go to `BUILDER_SCHEDULING_POLICY`. `callgrind.sh` names the path |
| status-line.txt | `lane/src/segment/format.rs` | hand | setting: it differs from the built-in format |
| step-back.json | `reviews/checkpoint.rs` | `make step-back-off`, `-on` | setting: `off`, the default being on; the GM's "suspend but not remove" |
| claims-deferred.json | `claims/index.rs`, `report.rs`, `ports.rs`, `cohort/push.rs` | `make claims-rekey`, hand | wanted, to the claims crate. 195 of its 202 rows name 19 deleted Python files: drop them; 7 are live |
| claims-ports.json | `claims/ports.rs`, `land_run/claims_wait.rs`, `cohort/push.rs` | hand, a port at a time | FINISHED: it takes only `.py` units, none is left outside specs/ and docs/, and no key of the claims index is one. Goes with `claims/ports.rs` (739 lines) and `ports/`. 18 index rows still say `ported` and owe a full check: `index.rs` keeps that reading until they have it |
| coverage-exempt.json | `tree/src/exempt.rs`, the landing's first pass (`land_run/cheap.rs`) | `make coverage-exempt PRUNE=1` | FINISHED: no entries. Its removal is 500 T72's, or T71's if that is still open: it goes with its reader, target and `COVERAGE_FLOOR_FULL.exempt_record`; the GM's words stand whole in 448's `request.md` |
| gm-attribution-baseline.jsonl | `checks/gm_attributions.rs` | its `--prune`, `--seed` | FINISHED: 0 bytes. The baseline goes, the check stays. `land_carry/carry/records.rs` names it but also serves the triage skips: that code stays |
| known-seeds.txt | `rust/phases/src/bin/hamlet.rs`, `measure/preflight.rs` | `make seeds` | wanted though empty (empty means no known bug); beside the hamlet driver |
| md-rolling.jsonl | `checks/md_size.rs`, `land_filing/guides.rs` | hand | wanted, 16 rows; to the checks crate |
| md-size-baseline.jsonl | `checks/md_size.rs`, `records/features/archive/size_row.rs`, `lane_batch/run/unowned/foreign.rs` | hand, `make archive-split` | wanted, 601 rows, only shrinks; the same |
| process-citation-baseline.jsonl | `process_checks/process_idents/{settings,checklist}.rs`, `core/comment_form/only.rs`, `plan/procedure/close/scope.rs` | hand | wanted, 473 rows; to process_checks. `only.rs` lets a light tree change it by this very path |
| tested-behaviors-baseline.jsonl | `process_checks/process_idents/tested.rs` | hand | wanted, 20 rows; the same |
| ratchets.json | `tree/src/measure/ratchet.rs`, `checks/run_plausible.rs` | hand | wanted (`TARGET_TIME_RATCHETED`), to the tree crate. The Makefile judges only the `done` row; `quick` and the unarmed `test-full` looked unused outside tests |
| work-budget.json | `trials`, `measure`, `claims/backlog.rs`, `tree/exempt.rs`, `rust/phases`, `rust/mode_a`; guarded by `guard_files.rs` | `make budget-set`, `-change`, `-accept`, `-program` | wanted, map data asleep while `map-work` is off; to the trials crate |

`.gitattributes` has no line for `docs/settings/`. "Beside its tool" means the crate's folder, not `scripts/`: the GM keeps that name for scripts alone.

Added since, judged at T71's start (2026-12-27):

| file | read by | written by | verdict |
|---|---|---|---|
| knobs.json | `lane_facts/knobs/list.rs`, for every reader of a knob; `lane_dispatch/review/setting.rs` | hand | stays in `.settings/`: it says what can be set, what each takes, its default and why, so it is about the settings and no exception list |
| pace.json | `pace/limits.rs`, `lane_facts/figure.rs` | hand | setting, stays: limits chosen for our work, each with its reason |
| sheets/ | `lane_facts` (a knob's `place`), `trials/setting_trials/` | hand; `trials.jsonl` by `make trials` | stays: the figures by which a setting's value is judged; `trials.jsonl`, a log, goes to the trials crate with S2187 |
| status-line.jinja | `lane/segment/format.rs` | hand | setting, stays (T70) |
| builder-steps.json | `checks/builder_steps.rs` | hand, `make builder-step-judged` | wanted; to the checks crate with S2187, since every promotion reads it by develop's shared build |
| ledger-readers.jsonl | `checks/ledger_readers.rs` | hand | wanted; to the checks crate |

The switches it lacked, `builders-light` (15, default 2), `compiler-places` (10, 8), `research-trees` (9, 3) and `other-cpu-cores` (4, 2): each live, each
differs from its default, its reason beside it in `.settings/switches.toml`.

## Elsewhere (FR-024)

| file | read by | verdict |
|---|---|---|
| scripts/gates/room_table.json | `cohort/src/cohort/room.rs`, printed when a test map fails for room | wanted; to the cohort crate. All 5 `where` paths are deleted Python files: name the Rust (`rust/phases/src/driver/plan.rs` holds HOMESTEAD_GROUND_FT; `rust/parked/` grow_gap and WEB_FABRIC_GAP) |
| scripts/tool-registry.json | `checks/tool_signals.rs`, `core/measure/tool_inventory.rs` | wanted, 41 tools; to the core or checks crate. Its `_doc` is T90's |
| scripts/container/chromium.pin, onnxruntime.pin | compiled into `rust/browser` and `rust/embed`, sourced by their install scripts and `setup-dev-env.sh` | wanted, stay beside the installers |
| .tooling/affects.json | `records/features.rs`, `cohort/open_features.rs` | wanted, stays |
| l7r-guard-permits.jsonl (the root) | nothing: the guard reads the one in the git directory | dead, a stray of 2026-11-29 with one row: T52 |

## The five templates in `.tooling/templates/`

All wanted, stay: `spec-template.md` and `plan-template.md` (`spec-amend`; the plan's also by `docs_mechanism.rs`), `trial-template.md`
(`author/src/trial.rs`), `phase-checklist.md` (`land_run/src/cheap.rs`), `derivation.md` (the budget steps, `efficiency-tooling/part-4.md`).

## What `/diagram/.tooling/` holds untracked: 15 names, read only, nothing touched

| name | size | written by | verdict |
|---|---|---|---|
| source-archive, source-archive.unpushed | 15 GB, 1 byte | the archive crate | not touched (FR-026) |
| sources-consulted.jsonl | 6.7 MB | every page read | kept: cannot be made again |
| page-cache | 409 MB | `research/src/pages.rs` | kept: a page may be gone from the web |
| model-cache | 2.7 GB | `setup-dev-env.sh` | kept: could be downloaded again, in use |
| prefixes.jsonl, download-ids.jsonl, feature-numbers.jsonl | 952 KB, 4 KB, 36 KB | `record/reserve.rs`, `downloads/add.rs`, `author/claim.rs` | kept: numbers handed out |
| search-seen | 572 KB, 137 files | `semantic/src/search.rs` | kept, still written. A day's memory (`SEEN_DAYS`), yet nothing removes an old file: 120 of the 137 were over a day old, and those can go |
| download-ids, feature-numbers, prefixes, source-archive, sources-consulted `.lock` | 0 | the same tools | kept |
| tooling-home.lock | 0 | nothing since 496 T20 deleted `make tooling-home` | dead: T52 may delete it in /diagram |

`.tooling/feature.json` is each tree's own pointer, ignored by git, and none stands in /diagram.

## For T71: a list moved into a crate's folder

A file in a crate's folder is part of what that crate's kept checks are keyed by (`inputs` in `rust/gate/crates/rustc/src/rustc/kept.rs`; only
notes are left out). So each change of the list runs again the checks of that crate and of the crates built on it. That weighs most on the
lists that change often: the Markdown size and process citation baselines, and the work budgets.
