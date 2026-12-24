# Which way of asking "which commit first had this word" is cheapest? (2026-12-24)

Builders ask it with `git log -S<word>`, up to nine at once, each for minutes. Asked here of `RESET_BOUND`, which stands in 5 files, at
6dae79c15b (38,371 commits), on a machine at a load of 60 to 75.

## The answer

**Ask HEAD which files hold the word, then the history of those files.** It takes seconds where the search as run took 5.6 to 8.6 minutes, and
`make word-origin` does it. **With changed-path filters in the commit-graph the second half falls from 2.6 s to 0.2 s.**

| way | seconds, best of 2 (both) | peak MB | MB read from disk (both) |
|---|---|---|---|
| as run: `git log -S<word> -- .` | 337 (514, 337) | 321 | 5,863, 2,078 |
| `git grep -l` on the tree's files, then `git log -S<word> -- <those files>` | 7.4 (27.5, 7.4) | 153 | 452, 464 |
| - its first half on HEAD instead, `git grep -l <word> HEAD` | 3.1 (3.8, 3.1) | 386 | 58, 2 |
| - its first half on HEAD, one thread | 5.9 (7.6, 5.9) | 229 | 125, 87 |
| - its second half alone | 2.6 (2.6, 3.2) | 156 | 1, 1 |
| - its second half with changed-path filters | 0.2 (0.2, 0.3) | 64 | 0, 0 |
| `make word-origin`, whole, git on its own threads (12:10 PM ET) | 12.5 (12.5, 13.6) | 465 | 82, 37 |
| `git blame` of one file | 0.3 (0.5, 0.3) | 61 | 4, 0 |
| `git log -L` of the one line | 0.5 (0.5, 0.5) | 77 | 0, 0 |
| `git log --grep=<word>`, no path | 0.6 (0.8, 0.6) | 40 | 17, 0 |

- **Blame and `log -L` answer another question**: which commit last changed the line, or how the line changed. A line reworded since the
  word came in gives the later commit.
- **The files that hold the word today are not enough**: a file made by a split or a move gives the commit that made it.
  `make word-origin` therefore asks the tree before the commit it found the same question, until one holds the word nowhere.
- **HEAD and not the files on disk**: each worktree has its own copy of every file to read, and all share one object store.
- **`git log --grep` over no path is cheap**: it reads messages alone. The guard refuses it because its brief says so, not on this figure.
- The peak counts the pack files git maps into memory, which the processes share. Of its own (`anon.py`), `git grep` on HEAD holds 232 MB
  on git's own threads and 160 MB on one, and `git log` over the files 105 MB. On one thread it took 9.8 and 4.9 s beside 20.0 and 5.8 s,
  so `make word-origin` asks with one.

## The filters

Written on a scratch clone sharing the objects: `git commit-graph write --reachable --changed-paths` took 29.5 s and 260 MB, once. The
file goes from 2.33 MB to 3.16 MB. A later `git commit-graph write --reachable` without the option took 2.3 s, kept the filters and gave
the new commit its own; that is the write `git gc` makes.

## Method

`m.py <label> <command>` gives the seconds, the peak resident memory and the blocks read from disk of a command and its children;
`run.sh` and `run2.sh` are the commands, run one at a time. The first run of a pair may find nothing in the page cache.
