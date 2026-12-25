# Two more crates out of core and the queue (519 T35, 2026-12-24)

The question: of the two cuts RN-251's reading named, which saves recompiling? Nothing was compiled to answer it.

## The answer

- **Built: `comment_form`, `ident_scope` and `test_files` out of `l7r_gate_core`**, into `l7r_gate_comments`. 34 crates stand above it,
  where 63 stood above the modules. Modeled before the move it saves 1,886 s, and replayed on the moved tree 1,789 s and 1.82M lines
  (0.45%) of the commits since 2026-12-20.
- **Dropped: the idle handout out of `l7r_queue`.** It saves 882 s (0.22%) and adds 197 crate builds. The reading had modeled 1,985 s.

| cut | lines moved, tests with them | crates above | modeled s saved | lines saved (M) | crate builds saved |
|---|---|---|---|---|---|
| core's three modules | 1,166 | 34, were 63 | 1,886 (0.47%) | 1.89 | 38 |
| the idle handout, above the queue | 1,605 | 16, were 27 | 882 (0.22%) | 0.37 | -197 |
| its walk and refusal alone | 898 | 16, were 27 | 470 (0.12%) | 0.21 | -209 |
| the held-idle readings, below the queue | 1,677 | 28 | -118 | 0.06 | -190 |

- **Why the handout saves little.** 16 commits edit what would move, and 3 of them edit no other library file of the queue. The other 13
  make the queue and everything above it stale anyway, with one crate more to build.
- It would also cost work the figure leaves out: `policy/kept.rs`, which stays in the queue, names `Verdict`, so that type would have to
  part from the walk that makes it.
- With the commits that change comments alone left out, the two cuts save 0.63% and 0.31%, and the order stands.

## Method

`cuts.py` runs 519 T23's `model.py` and `replay.py` (`docs/records/measurements/2026-12-23/519-t23-shared-crate-cuts/results.md`) with core read as a fourth
shared crate. A commit is charged each crate it edits and, unless it edits tests alone, every crate above. The commits are the 773 to
`rust/` from 2026-12-20 00:00 to `b7ebe40ae7`. `replay.txt` holds the runs before and after the core cut. To rerun, from a tree's root:
`python3 <this folder>/cuts.py . . b7ebe40ae7 "2026-12-20 00:00"`.

## Limits

- The seconds are T23's fit of compile time by lines; whether anyone waited on them was not measured.
- The reading's own script for the handout is not on record (`cand.py` was not kept), so its cut was rebuilt here from its size, 1,030
  library lines, and its description. It charged an edit by item; this charges it by file.
- The after figure is a little under the model's. The likely reason, not checked: a commit that edited core and a moved module together
  now builds one crate more.
