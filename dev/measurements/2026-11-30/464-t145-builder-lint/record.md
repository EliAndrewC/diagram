# 464 T145: should builders lint, or only the correctness tier with clippy --fix?

Measured 2026-11-30 from recorded logs only (no compile, clippy or cargo: the containers were at their shared memory cap).
Logs: `<common>/l7r-events/*.jsonl` (rust `lint` Phase lines), `<common>/builder-pool.log`, `<common>/l7r-lane/{lane,repairs}.jsonl`,
`<common>/l7r-lane/attempts/*.log`, with `<common>` = `/diagram/.clones/diagram-backlog/.git`. Lint applicability: clippy 1.87's lint
list (the repository's toolchain is 1.87.0), https://rust-lang.github.io/rust-clippy/rust-1.87.0/index.html, extracted by
`clippy-applicability.py` into `clippy-applicability-1.87.json`. `cargo clippy --fix` applies only `MachineApplicable` suggestions.

Commands (rerun from this folder):

    python3 -I clippy-applicability.py <downloaded index.html> > clippy-applicability-1.87.json
    python3 -I builder-lint.py                                   > out-since-0200Z.md   # the task line's window
    python3 -I builder-lint.py --since 2026-11-30T05:30:00Z      > out-since-0530Z.md   # the debt-free window: the decision's

Why two windows: from 02:20Z to 05:22Z develop carried lint debt (the land tier ran 241 red lint lines over every crate,
`match_same_arms` in 211 of them at 03:30-04:19Z, then `similar_names`/`too_many_lines` sets), and every builder tree linting then
inherited it. The script sets aside a builder red whose crate and lint set another tree also showed red within 2 h (a GUESS knob,
`INHERIT_S`), but that filter misses debt with a slightly different set, so the 02:00Z window overstates the builders' own reds.
From 05:30Z on the land tier ran 281 lint lines with 0 red: the debt-free window, 05:30Z-12:47Z (7.3 h).

## The figures (05:30Z-12:47Z unless said)

| what | figure | source |
|---|---:|---|
| builder-tree lint runs / machine minutes | 210 / 130.8 min (37.4 s a crate line) | section 1 |
| check-tier lint runs / minutes / reds | 209 / 54.1 min (15.5 s a line) / 3 | section 1 |
| land-tier lint runs / minutes / reds | 281 / 91.2 min / **0** | section 1 |
| hand-ins (pool `done` with a commit) | 71 (63 touch `rust/**/*.rs`) | section 2, git show |
| linted in the builder / not | 58 / 13 | section 2 |
| linted hand-ins with a red lint of their own (the tier would eject with builder lint off) | 20 of 58 (34%) | section 2 |
| of those, every lint MachineApplicable (clippy --fix clears it) | 5 (25%) | section 2 |
| left red after --fix: projected ejections with builder lint off | 15 | section 2 |
| cross-check: unlinted rust hand-ins actually ejected on lint | 2 of 8 (25%) | section 2 |
| lint minutes inside linted hand-ins' spans (what OFF saves) | 128.5 min (2.22 a hand-in) | section 2 |
| repair builder minutes per lint ejection (r61, r65, r67, r69, 02:00Z window) | 11.1, 2.2, 3.1, 9.7; median 6.4 | section 4 |
| ejection to re-hand, wall | 19.7, 8.8, 12.3, 14.4 min | section 4 |
| check-tier run, mean / median | 3.6 / 1.7 min | lane.jsonl `run` tier check |
| builders' own red-to-next-lint minutes, a red hand-in | 4.3 min | section 1, task-time's method |
| MachineApplicable share of the lint names on own builder reds | 6 of 39 | section 3 |

The own reds' lints, most first: too_many_lines 9, similar_names 5, needless_pass_by_value 4 (none of them MachineApplicable);
doc_markdown 2, doc_lazy_continuation, unnested_or_patterns, explicit_auto_deref, redundant_closure_for_method_calls 1 each
(MachineApplicable). The three measured lint ejections: r69 (461 T234+T200) `doc_markdown` x4 - clippy --fix clears it; r67
(464 T122+T109) `similar_names` - it does not; r65 (464 T104) `format_push_string`, `many_single_char_names`, `similar_names` on
`rust/guard`, the very set the land tier showed red on `rust/guard` at 04:30-05:13Z: inherited debt, ejected against the change that
touched the crate.

## The two sides (machine minutes, 05:30Z-12:47Z)

- ON, today: 128.5 min of builder lint.
- OFF with the tier applying --fix, the task line's own rule (each ejection a repair builder, median 6.4, plus one tier run, mean
  3.6; each --fix-cleared red a fix pass, GUESS two check-tier crate lines, 0.5): 15 x 10.0 + 5 x 0.5 = **152.9 min**.
- OFF crediting the fix the original builder no longer makes (its red-to-next minutes, 4.3, taken off each repair): 88.4 min.
- OFF also adds each ejected change's ejection-to-re-hand wall (8.8-19.7 min measured) to its landing, 15 times in 7.3 h, and a
  revert on develop each time.

**Recommendation: keep builder lint on (BUILDER_LINT=1, 464 T123 stands); do not build the tier-fix change.** By the task line's
rule ("kept only if the measured ejections plus repair minutes stay under the builder lint minutes saved") OFF costs 152.9 against
128.5 saved. The credited reading (88.4) saves at most ~40 machine minutes in 7.3 h while adding ~15 ejections, ~3 h of summed
change latency and 15 reverts; the machine-fixable share is too small (5 of 20 red hand-ins) for --fix to change that.

## The levers this prices instead (filed)

- The land tier's lint is a third pass: 281 runs, 91.2 min, 0 reds in 7.3 h while the check tier linted the same changes (209 runs,
  54.1 min). The largest lint cost that found nothing. 464 T148.
- A builder's lint costs 37.4 s a crate line against the check tier's 15.5 s: 2.4x. 464 T149.
- builder-checks running `clippy --fix` before its lint would clear 5 of the 20 own-red hand-ins without a fix round. 464 T151.
- The check tier's lint-changed blames a crate's existing lint debt on the change that touches it (r65). 464 T150.

Not measured: the build-slot waits builder lint causes (the task line's second cost); it needs the sampler's slot spans per step.
