# 468 T266: `measure fixup-builders` marks each lint --fix crate against its builder's last clean lint, 2026-12-06 00:00-06:20Z

Measured 2026-12-06 at ~06:45Z by 468 T266's builder, over 468 T264's window (`dev/measurements/2026-12-06/468-t264-fixup-builders/`).
The full output is `fixup-builders.txt` beside this file, made by
`make fixup-builders SINCE=2026-12-06T00:00:00Z UNTIL=2026-12-06T06:20:55Z` (stdout alone). No fix-up builder was dispatched from
06:20:55Z to 06:40Z (`make fixup-builders SINCE=2026-12-06T06:20:55Z`: 0 builders), so this window is the one there is.

## Verdict: 468 T262's skip would have saved 10.1 to 23.6 of the 4 finished fix-ups' 142.5 minutes (7% to 17%)

- **Each crate a run lint-fixed is now marked** `first` (no earlier clean lint of it in the builder), `changed` (an edit of its
  own files since that clean lint began), or `UNCHANGED since <run>`. A crate whose own files were not edited but a crate it builds
  on was is marked `(dep edited)`. A lint's kept key reads a dependency's interface (`rustc/kept.rs`), so T262 may or may not skip
  those.
- **The 4 finished fix-ups** (r267, r268, r270, r273; 142.5 min dispatch to fixed), in minutes:

  | builder | first | changed | UNCHANGED | of it, dep edited | UNCHANGED, no dep edited |
  |---|---|---|---|---|---|
  | r267 | 4 (4.3) | 4 (3.9) | 1 (0.7) | 1 (0.7) | 0.0 |
  | r268 | 2 (7.1) | 0 | 2 (3.2) | 0 | 3.2 |
  | r270 | 3 (7.6) | 0 | 0 | 0 | 0.0 |
  | r273 | 11 (29.6) | 3 (10.4) | 6 (19.7) | 4 (12.8) | 6.9 |
  | **all 4** | 20 (48.5) | 7 (14.3) | **9 (23.6)** | 5 (13.5) | **10.1** |

  - Their lint --fix minutes add up to 86.4, which matches T264's 86.5 (rounding).
  - **T262's saving is 10.1 to 23.6 min.** The lower figure is the UNCHANGED crates with no dependency edited. The upper figure
    also counts those whose dependency was edited.
  - **The dep flag is coarse.** Every gate crate builds on `l7r_shared`, so any edit there marks every gate crate `dep edited`.
    The edit has to change shared's interface before a lint key moves.
- **r274** was still running past the window (to 06:42Z and on). Its rows so far: UNCHANGED 3 (11.8 min), 9.3 of it with no
  dependency edited. Its `make crate-checks CRATE=rust/guard/shared` ran 3 times over an unchanged shared: runs 6, 7 (killed at
  600 s) and 8.
- **The check against 468 T252's hand reading of r273** (`468-t252-partial-rerun/builder-split.txt`, its UNCHANGED crates):

  | T252 run | crate | T252 | tool (its run number) |
  |---|---|---|---|
  | b | land 1.65 | UNCHANGED, clean at a | first (2): run 1 ended red on measure, and its result shows only measure's failure |
  | c | land 2.6 | UNCHANGED | UNCHANGED since 2 (dep edited: measure, which land builds on, was edited) |
  | e | measure 4.6 | UNCHANGED, clean at c | UNCHANGED since 3 (dep edited) |
  | e | land 2.2 | UNCHANGED | UNCHANGED since 3 (dep edited) |
  | e | rustc, task, shared | changed | first, first, first: run 6 ended red on shared and named none clean |
  | g | measure 3.35 | UNCHANGED, clean at f | UNCHANGED since 8 (dep edited: shared's `closed.rs`) |
  | h | measure 3.6, shared 3.3 | UNCHANGED | UNCHANGED since 9, both |

  - The tool agrees on 6 of T252's 7 UNCHANGED crates: 19.7 of T252's 21.3 min.
  - The one it misses, land at b (1.65 min), T252 read from the lint log the builder wrote and later removed. Its transcript
    showed only the tail of measure's failure. The tool reads such a crate as `first`: it errs toward fewer UNCHANGED, never more.
- **Two of the method's rules were found by reading r274, the first draft's outliers.**
  - **A slot line's code is not a crate's verdict.** A `slot-small` line's code 2 means the lint waited for a wide slot (451
    T425), not that it went red.
  - **An echoed exit hides a red.** r274's run 1, `timeout 170 make lint-fix ...; echo exit=$?`, was cut at exit 124. r273's run 2
    sent its output to a file and echoed `exit 1`. Neither is an error to the harness. A run now ends green only where its result
    is no error, its notification says `completed`, and its text holds no `make: *** ` line, no ` FAILED on ` line and no echoed
    nonzero `exit N`.

## Levers priced and filed

- **468 T262** (filed by T252; `lint --fix` skips a crate whose strict lint stands green): priced above at 10.1 to 23.6 min of
  142.5 in the window's 4 finished fix-ups, plus 9.3 to 11.8 in r274 so far.
- **468 T269, filed by this task:** `lint --fix` writes each crate's verdict (clean, red, or kept by T262's skip) on a Phase line.
  - The tool could then read a crate clean inside a red lint-only run: today it sees only the run's own ending, or a
    `lints clean` line the builder happened to show. In this window that left r273's land at b (1.7 min) and rustc and task at run
    6 unread.
  - After T262 it would also see the skips themselves. A skipped crate otherwise leaves no line, and its saving shows only as
    minutes gone.
  - It lands after T262, in the same file (`rustc/lint/fix.rs`).
- **Not filed: a builder's `timeout N make`.** There were 19 such calls in the 50 builder transcripts since 2026-12-05 00:00Z.
  One cut its own run: r274's `timeout 170 make lint-fix`, 2.9 min lost, then run again. That is too small and too rare for a
  guard.

## Method (commands, units)

- `make fixup-builders SINCE=2026-12-06T00:00:00Z UNTIL=2026-12-06T06:20:55Z`. This is `l7r-gate measure fixup-builders --common
  <git common dir> --root <tree top>`. Its method is in the headers of `rust/gate/crates/measure/src/measure/fixup_builders.rs`,
  `fixup_builders/transcript.rs` and `fixup_builders/edits.rs`:
  - **A crate's lint in a run** runs from its first `slot-small` line to the next crate's, or to the run's first build (as T264
    measured it).
  - **It is CLEAN** where any of these holds:
    - the run's first build began (`make crate-checks` stops at its first red step);
    - the run ended green;
    - its result names the crate in a `lint --fix on <dir>: ... lints clean` line.
  - **An edit** is one of:
    - an `Edit`, `MultiEdit`, `Write` or `NotebookEdit` call that its result did not refuse;
    - a write found by `l7r_shared::tree::walk` (the guards' shell walk) in a Bash call that no hook blocked.

    It is stamped with the call's time and counted only under the builder's tree. A relative path is read from where the shell
    stood: a foreground call's `cd` carries to the next call.
  - **An edit belongs** to the crate with the longest directory that holds it, among the crates linted and those they build on.
    The crates a crate builds on come from its `Cargo.toml` `path` entries in every dependency table, followed through.
  - **A crate's lint is marked** against the latest clean lint of the same crate that ended by its start. The edits counted run
    from that clean lint's start to this lint's start.
- **Not seen, so an UNCHANGED may hide a change:**
  - a file a make target writes;
  - a git write of the whole tree;
  - a hand-in's carry onto a moved base.
- **Seen but not a key change:** an edit of a comment alone. So a `changed` crate may be one that T262 would skip.
- Units: minutes to one place (wall clock); times are UTC.
- The 4 finished builders' figures are each builder's own `lint --fix by crate` line. The window line in `fixup-builders.txt` also
  counts r274, which is unfinished.
