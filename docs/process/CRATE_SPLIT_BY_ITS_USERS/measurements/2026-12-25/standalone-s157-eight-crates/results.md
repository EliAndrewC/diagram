# The eight shared crates builders compile most: which cut spares them minutes (standalone S157, 2026-12-25)

The question: `check_rounds`, `records`, `hooks`, `tree_walk`, `lane`, `lane_facts`, `event_log` and `base` are the crates a builder's
check most often compiles again. For each, who uses which part, which part changes, and what would moving a part out spare? Nothing was
compiled to answer it.

## The answer

- **One cut pays: `l7r_base` in three.** What `tree_walk` needs of it goes at the bottom (11 files, 2,620 lines), what `records` needs
  besides goes above that (19 files, 3,659 lines), and the rest stays. It spares about 119 of the 6,859 build minutes builders spent
  from 2026-12-22 to 2026-12-25 12:18Z (1.74%, about 34 minutes a day), and 0.57% of the modeled seconds in the replay by commits.
- **The other seven stay whole.** The best cut found for each spares 0 to 7 minutes of the 6,859.
- **The task's guess was too high.** It hoped for 150 minutes a day. With every file that can stand alone a crate of its own, and
  a new crate costing nothing, `base` would spare about 306 minutes over the 3.5 days and no other crate more than 57.

| crate | library lines | crates that name it | commits since 12-20 | the most any cut could spare | best cut found |
|---|---|---|---|---|---|
| `base` | 11.3k | 81 | 92 | 306 min | 119 min, in three |
| `lane` | 9.5k | 40 | 98 | 57 min | 3 min |
| `check_rounds` | 6.6k | 39 | 27 | 42 min | 7 min |
| `records` | 12.0k | 64 | 74 | 34 min | 3 min |
| `lane_facts` | 1.7k | 39 | 17 | 23 min | 2 min |
| `hooks` | 2.7k | 27 | 24 | 21 min | 2 min |
| `event_log` | 3.6k | 26 | 19 | 11 min | 3 min |
| `tree_walk` | 8.8k | 13 | 24 | 5 min | 0 min |

- **Why so little.** A builder's wide build mostly follows a newer develop, which brings many edits at once. In 416 of the 675 builds
  that made four or more of the eight stale, `base` itself had been edited, and in 278 three or more of the eight had. A cut helps
  only where nothing else below the crate moved.
- **Why `base`.** Everything stands on it, and `tree_walk` and `records` use little of what changes in it. `tree_walk` names 6 of its 58 files.
- **One name worth moving with it.** `check_rounds` stands on `lane_facts` for one constant, `agent::PROC_ENV`. Moved below both, it
  spares 12 minutes alone, and 131 minutes (1.91%) together with the cut of `base`.

## The cuts of `base` weighed

| what goes below | lines moved | minutes spared | share |
|---|---|---|---|
| what `tree_walk` needs | 2,620 | 62 | 0.91% |
| what `tree_walk` and `lane_facts` need | 4,299 | 85 | 1.24% |
| what `tree_walk` and `records` need | 6,279 | 95 | 1.39% |
| what those three and `check_rounds` need | 8,078 | 99 | 1.44% |
| **in three: `tree_walk`'s, then `records`'** | 6,279 | 119 | 1.74% |
| in four: `lane_facts`' between them | 6,402 | 117 | 1.71% |

- The bottom piece: `builder_pool`, `env`, `kept_text`, `layout`, `names`, `py_text`, `pyjson`, `regex`, `shape`, `shape/bodies`, `spelled`.
- The middle piece: `arena`, `blocked`, `change_kind`, `html_text`, `iso`, `log`, `os_lock`, `plan_text`, `session`, `sha1`, `signal`,
  `spawn`, `tempdir`, `tempdir/signals`, `tool`, `tooling_home`, `transcript`, `url_host`, `work_base`.

## Method

- `replay.py` takes each `build` row of a builder's `builder-checks` or `rust-test` in trees b1 to b11 (9,395 rows, 6,859 minutes with the waits for
  a compiler place taken out). It works out which crates were stale: those the build needs whose files, or whose dependencies' files,
  changed since that tree last built them, by the tree's reflog and the task's own commit. A cut is laid over the same builds, and
  each build's minutes are cut by its share of modeled seconds spared (501 T90's fit, in `model.py`).
- `who.txt` says who names each file and how many commits edit it. `climb.txt` holds, for each crate, the most a cut could spare
  (`free`) and the best cut in two (`climb`). `edges.txt` drops each dependency on one of the eight alone. `cuts.txt` holds the cuts of `base`
  and the replay by commits, 1,101 of them since 2026-12-20.
- The check on the model, `check.txt`: over the 2,825 builds that logged a count, it predicts 23,299 crates compiled where 26,031 were
  logged, with a median difference of 0 a build.

To rerun, from this folder: `python3 cuts.py <tree> <git dir> <phase.jsonl> 2026-12-22`. The phase rows read were
`~/.claude/jobs/dee7e504/tmp/ttt-1225/phase.jsonl`, too large to keep here.

## Limits

- The minutes are modeled. No build was timed before or after a cut, and whether someone waited on each was not read.
- 80 of the 119 minutes fall on one day, 2026-12-24. All four days show a saving.
- The cut makes 525 more crate builds, each charged 0.95 s. If a small crate costs more than that, the saving is smaller.
- The builds are laid over the crates as they stood at `8426089ce2`, not as they stood when each build ran.
- The search for the best cut in two was stopped at 700 s a crate. For `lane` and `records` it had tried 71 and 54 cuts, so a better one may
  exist, though never past the "most any cut could spare" column.
- Failed builds are in the 6,859 minutes. 445 rows were left out, their tree or crate being gone.
