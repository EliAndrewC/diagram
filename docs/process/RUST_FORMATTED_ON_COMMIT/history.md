## 2026-12-16: a pre-commit hook formats, and the gate's check stays

- **Weighed**: how Rust comes to be formatted with no one remembering to, which the GM asked for (477 T658, his words in
  `specs/477-lane-builder-followups/request.md`). Until then `make static` and the lane gate checked the format and `make lint-fix`
  applied it. 477 T658 measured before anything was built: 0 of the lane's reds or fix-up rounds were formatting's alone in 7
  days, and the one format red of 160 gate runs came from a commit made by hand past `make builder-done`.
- **Taken**: 477 T665's git pre-commit hook, as `staged_formatted`, `staged_text_only`, `never_refuses` and `set_in_every_tree` state
  it; `why.md` gives each rule's reason.
- **Rejected**: a hook that refuses a commit it cannot format. It would stop the lane's commits and the replays of `make file-staged`
  (477 T665's plan, `specs/477-lane-builder-followups/archive/plan-done/462-T665-T665.md`).
- **Rejected**: dropping the gate's `rust format --check` once the hook stands (477 T665 and
  `docs/process/audits/format-check-kept.md`; `gate_check_kept`). The one escape measured was a commit made by hand, the kind a
  skipped hook lets through again. The check costs 19.2 s a gate run, the mean of 160 runs
  (`docs/process/RUST_FORMATTED_ON_COMMIT/measurements/2026-12-16/477-t658-format-reds/record.md`).
- **Reopens**: for the gate's check, 0 of the last 50 landed tasks with a format red, the hook in force in every tree over that
  window (a GUESS), and no commit made with the hook skipped in it (the audit entry is `docs/process/audits/format-check-kept.md`).
- **Measurements**: `docs/process/RUST_FORMATTED_ON_COMMIT/measurements/2026-12-16/477-t658-format-reds/record.md`.

## 2026-12-20: the hook formats nothing where rustfmt is not on the PATH

- **Weighed**: what the first run of this decision's measure says of it (495 T62). Since the hook landed, 1 of 71 gate runs was red
  on the format, on a commit that 495 T35 handed in from a tree with the setting. Replayed through the hook, that text is skipped with
  "no rustfmt on the PATH", and is formatted once `~/.cargo/bin` is on it. Either the rules are wrong, or the hook misses its tool.
- **Taken**: the rules stand, and the hook, for `staged_formatted`, is to find rustfmt where the toolchain is installed, as `make format FILE=` does; 495 T65
  is filed for it. `gate_check_kept` caught the one unformatted commit, which is the case it was kept for.
- **Rejected**: counting the 50 landed tasks that would reopen `gate_check_kept` from the day the hook landed. A hook that finds no
  rustfmt is not in force, so the count starts when 495 T65 lands.
- **Reopens**: a commit of more than 0 of the last 50 landed tasks red on the gate's format step (a GUESS), counted from 495 T65.
- **Measurements**:
  - `measurements/results/2026-12-20T01-43-29Z/`: 71 gate runs, 70 green; 1 task of the 259 landed turned the step red; the hook's
    5 replies found in transcripts all say it skipped, and none says it formatted a commit.

## 2026-12-20: the hook takes the installed rustfmt before the PATH's

- **Weighed**: where the hook is to look for rustfmt (495 T65), given that the PATH of the shells and processes that commit does not
  hold it.
- **Taken**: the account's `~/.cargo/bin` first, then the PATH, for the reason `why.md` gives at `staged_formatted`. Replayed through
  the new hook with the same PATH, the commit that turned the gate red (c7913e5075) is formatted. The hook now costs what it was
  built to cost: 70 files took 9.3 s to commit, about 0.13 s a file (one timed commit, 2026-12-20); a commit holds 6 Rust
  files at the median and 35 at the 95th percentile (519 commits since 2026-12-13).
- **Rejected**: putting `~/.cargo/bin` on the PATH of the shells and the lane. Each process that commits would have to be started
  with it, and one that is not would skip the format again, unnoticed.
- **Reopens**: the entry above's trigger, whose count starts with this change; or a commit held up by the hook for more than 60 s
  in more than 0 of the last 50 landed tasks (both numbers a GUESS).

## 2026-12-25: a text already found formatted is given to no rustfmt

- **Weighed**: the hook formatted each staged file again just after `make builder-checks` had found the same text formatted (S1795).
  7,283 Rust files went through commits in a day, and each took about 0.13 s of processor time, of which rustfmt was about 0.05 s and the
  hook's own small programs the rest.
- **Taken**: `known_text_skipped`, and a hook that starts no program for what bash can do itself. A commit of seven files, the median,
  takes 0.12 s of processor time in place of 0.71 to 0.82 s. `staged_formatted` stands for every other text.
- **Rejected**: asking a word of the gate program, which may first have to be built; and keeping what the hook itself finds formatted, since
  only 281 of the 7,283 files had been in an earlier commit of that day.
- **Reopens**: the gate's `rust format --check` red on a text the hook passed as known, once.
- **Measurements**: `docs/process/audits/format-known-texts-at-commit.md`.
