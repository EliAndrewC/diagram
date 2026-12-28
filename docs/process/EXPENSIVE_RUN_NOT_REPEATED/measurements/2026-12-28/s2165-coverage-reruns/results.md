# Coverage runs begun again before the lines the last one named were worked on (S2165)

Measured 2026-12-28. The question is the GM's (RN-087, `F503/rulings-2026-12-05/part-2.md`): do coverage runs start again while files
the last run named uncovered stand unchanged, often enough to be worth a refusal that names those files? The fix-up brief has said
"COVERAGE GAPS: ALL OF THEM, THEN ONE RUN" since 0bdb5f5e0e (2026-12-05 22:10Z).

## What was counted

A coverage run is one call by a builder or a session in its own tree that ran `rust cover` (`make crate-checks`, `make rust-cover`,
`make builder-checks` with coverage, or the tool itself), read from the `cover-build` and `cover-run` Phase lines of
`<git common dir>/l7r-events/`. The lane's own gates are left out. Each run was matched to the call that began it in the saved
transcripts, and each file named by `<file> - lines no test reaches: <lines>` in what that transcript read was taken as named. A call
asked again while its run went on is one run.

- **The period.** 2026-12-18 04:00Z to 2026-12-28 04:00Z. No coverage run stands after 2026-12-25 06:33Z: main's last
  commit is of 2026-12-21, and a builder runs coverage mostly to mend a red landing gate.
- **What was read.** All 135 runs matched in it, 411.8 of the 444.2 minutes the Phase lines give (93%).
- **What could not be.** The transcripts from the brief's change to 2026-12-18 04:00Z are deleted. 603.5 minutes of coverage stand in the
  Phase lines of those days, and what was edited between those runs cannot be known. Nor can a count from before the brief be had, so this
  says how often it happens now, not that the brief is why.

The minutes are those of the coverage steps, and the builder waits on them. The lint and tests before them in the same call are not in them.

## What was found

| runs | count | minutes | of them in pool builders |
|---|---|---|---|
| all | 135 | 411.8 | not split |
| a second or later run in its session | 73 | 118.6 | not split |
| of those, after a run that named uncovered lines | 39 | 52.2 | 29 runs, 31.0 min |
| (a) nothing at all changed since | 1 | 1.0 | 0 |
| (b) something changed, but no named file and no test of one | 1 | 0.4 | 0 |
| (c) some named files worked on, others not, at most | 11 | 21.0 | 5 runs, 5.4 min |
| (d) every named file worked on | 26 | 29.7 | 24 runs, 25.6 min |

(a) to (d) add to the 39. Each of the 39 was read by hand; `pairs.tsv` has a line for each. "Worked on" is the file or its tests changed.
(c) is a bound from above: a pair where that was not plain was put there.

- **The leak asked about is 2 runs, 1.4 minutes in ten days**, (a) and (b), 0.3% of the coverage minutes. Both are one session outside
  the pool, in the tree `one-build` on 2026-12-24, with a test that had failed in between.
- **His fuller form, refused while ANY named file is unworked, would have met at most 13 runs, 22.4 minutes**, 5.4% of the coverage
  minutes. The longest is 7.3 minutes, a third of it. In pool builders it is 5 runs, 5.4 minutes: large sets (14 to 45 files) worked in parts.
- **Read by the letter, it refuses right work.** In 16 of the 39 (11.3 minutes) no named file had itself changed. In 12 of those 16 every
  gap had been worked on: a crate's tests stand in files of their own (`foo/tests.rs`), so a gap in `foo.rs` is mended without touching
  it. A refusal would have to know which test file answers for which source file, which nothing records.

14 more repeats, 23.8 minutes, came with no edit after a run whose output named no lines where the session read it. They are no such leak:
most are one run asked for again under `timeout 170`, some asked other crates, and three followed a run stopped at its call's ten minutes,
which `CHECK_OUTLIVES_ITS_CALL` has since mended.

## To get it again

The minutes: the Phase lines with `step` `cover-build` or `cover-run`, `make` one of `crate-checks`, `builder-checks`, `rust-cover`, and a
`clone` under `.worktrees/` other than `land`, overlapping spans of one clone counted once. The pairs: each line of `pairs.tsv` gives the
start of both calls, to be found in `~/.claude/projects/` while those transcripts last, about ten days.
