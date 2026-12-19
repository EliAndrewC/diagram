# Citation trial: REVIEW_OWED_ON_OCCASION (495 T23, 2026-12-19)

<!-- PROCESS: NONE -->

The run's figures, as `docs/process/procedures/process-decision-conversion.md`'s figures step asks.

## Minutes

| part | wall clock |
|---|---|
| 2026-12-19T12:37:34Z to 2026-12-19T13:41:42Z | 64.1 min |

## Tokens

The builder (`BUILDER-BRIEF 495 T23`, each a transcript of its own; totals count fresh input, cache reads and output):

| round | calls | fresh | cache_read | output | total |
|---|---|---|---|---|---|
| builder 1 (366c201c) | 14 | 320,893 | 2,528,692 | 34,511 | 2,884,096 |
| fix round (2a15bba8) | 26 | 237,607 | 4,300,573 | 40,094 | 4,578,274 |

Builder total 7,462,370.

Close-out dispatches, by agent type (33 transcripts, this figures step's own included):

| agent type | dispatches | calls | fresh | cache_read | output | total |
|---|---|---|---|---|---|---|
| close-out-runner | 25 | 62 | 229,866 | 509,304 | 29,609 | 768,779 |
| process-format | 3 | 6 | 121,049 | 23,675 | 13,394 | 158,118 |
| process-drift | 1 | 4 | 105,073 | 151,855 | 13,079 | 270,007 |
| verdict-apply | 3 | 17 | 81,691 | 290,254 | 10,804 | 382,749 |
| fix-reader | 1 | 6 | 89,492 | 223,093 | 7,014 | 319,599 |
| all | 33 | 95 | 627,171 | 1,198,181 | 73,900 | 1,899,252 |

The stages that fell back to general-purpose (485 T145): none.

Main-session turns: 1 (the workflow).

## Sites

From `/diagram/.git/l7r-handoffs/495-T23-sources.md`.

Cited before (bare): `scripts/gates/review-gate.sh:2`, `rust/guard/src/guards/pair_hooks.rs:1`.

To cite by rule: `owed.rs`, `owed/declared.rs`, `owed/redrawn.rs`, `owed/redrawn/placed.rs`, `owed/marks.rs`, `owed/hidden.rs`,
`owed/discharged.rs` and the Makefile's `review-discharge`, `prereq.rs`, `prereq/scoped.rs`, `arbiter.rs` (`unit_ruled`),
`review-gate.sh`, `review-tree.sh:173-190`, `pair_hooks/dropped.rs`, `pair_hooks.rs` (`stop`), the Makefile's
`dispatch-dropped`; docs: `reviews/part-1.md`, `feature-work/part-2.md:44` and `part-3.md`, `buildings/part-2.md` and
`part-9.md:50`, and five agent files' "When you are dispatched" (glyph-check, settlement-review, building-review,
size-audit, fix-check). Added by the second builder: `review-gate.sh`'s `REVIEW_GATE_OK` branch (`escape_skips_refusal`).

Left uncited, with why:
- root `CLAUDE.md:82`: its full text is in reviews/part-1.md.
- the constitution and `.specify/templates/`: governance text and forms copied into each plan.
- `sync-with-main.sh:498`, `land/cheap.rs`: run the whole gate, decide no rule.
- `owed/cli.rs`: parsing. `owed/deferred.rs`: PORT_DEFERRED_REVIEWS_RECORDED's. `reviews/snapshot.rs`: writes prompts.
- audits pages: descriptive.
- `prereq.rs`'s unit-not-owed refusal: names a slug, deciding no occasion (second builder).

## Duplicates

None found recorded by another converted ident.

## Verdicts' findings per run

| run | findings |
|---|---|
| format1 | 12 (BROKEN) |
| facts1 | 3 |
| format2 | 0 |
| format-close | 1 (decisions_weighed, history.md drift-run entry), kept as format-close-new |
| drift1 | 66 claims: 62 IN-STEP, 4 DRIFTED |

## Missed sites and procedure changes

Not read into this file by the runner; the session adds them with what found each. The sources file records one site set aside by
495 T28 (`escape_skips_refusal`, found by the format run's `behavior_named`).

## Measured as trial 5 was (a measure-reader, 2026-12-19)

The tokens above leave out the fix round's builder, its plan review and the last filing; these count all 36 close-out agents.

| part | working min | turns | tokens |
|---|---|---|---|
| builder 1 (met the context cap, nothing written) | 5.8 | 14 | 2,884,096 |
| builder 2 | 20.8 | 26 | 4,578,274 |
| close-out | 36.6 | 116 | 3,123,199 |
| total | 63.1 | 156 | 10,585,569 |

Waits apart: 16.0 min in the pool's queue before the first brief, 2.0 min between steps. The close-out's longest: the builder round of 495
T28, 13.64 min and 1,142,036 tokens; format runs and their applies, 10.36 min and 673,398. Findings: format runs 12, 0 and 1, the
facts reader 3; drift 4 of 66 claims, each a fault older than the conversion (495 T30 to T33). Not measured: the coordinator's own
turns, and why `l7r-gate` was built again.
