# Conversion: STALLED_SESSION_MARKED (526 T49), 2026-12-25

Sources: `/diagram/.git/l7r-handoffs/526-T49-sources.md`, `/diagram/.git/l7r-close-out/526-T49-*.md`. Tokens:
`make spent TASK="526 T49"`, its tables as printed; this figures step is counted only as far as it had run when measured.

## Wall clock

2026-12-24T20:28:01Z to 2026-12-25T04:01:03Z = 453 min.

## Tokens

| builder | calls | in | cached | out | total |
|---|---|---|---|---|---|
| /home/agent/.claude/projects/-diagram--worktrees-light2/8397fc51-5681-4d80-8a1d-2fed5868e348.jsonl | 26 | 186,970 | 3,650,291 | 35,186 | 3,872,447 |

| agent type | n | calls | in | cached | out | total |
|---|---|---|---|---|---|---|
| fix-reader | 3 | 19 | 162,860 | 606,561 | 16,179 | 785,600 |
| close-out-runner | 22 | 64 | 140,822 | 523,708 | 35,506 | 700,036 |
| verdict-apply | 5 | 22 | 90,471 | 308,887 | 13,021 | 412,379 |
| process-format | 4 | 8 | 113,420 | 41,671 | 19,806 | 174,897 |
| process-drift | 2 | 7 | 62,890 | 96,159 | 7,917 | 166,966 |
| claims-triage | 2 | 4 | 31,087 | 11,694 | 2,499 | 45,280 |
| total | 38 | 124 | 601,550 | 1,588,680 | 94,928 | 2,285,158 |

Builder plus close-out dispatches = 6,157,605 tokens in 150 calls.

Main-session turns: 1 (this workflow). Stages that fell back: none.

## Sites

Found and cited (the source notes; all uncited before but the module header):

- `stall_watchdog_hooks.rs`: judge, run, pass.
- `pass.rs`: RETRY_SLACK, in_retry_wait, LONG_RUN, long_run, warn_long, asking_gm, transcripts, clone_of, unfinished, judge,
  lane_works, headless, host_pane, resume_command, input_empty, act, mark.
- `pass/leaked.rs`: LEAK_AGE, by_design, leaks.
- `pass/lane_watch.rs`: start, line, carrying the pointer rule `lane_watchdog_watched`.

Found and left uncited, with why:

- The hook's wiring in `.claude/settings.json`: no comment form (the `l7r-hook` dispatcher).
- `lane_base/src/locks.rs:119`, `lane_watch/src/wake.rs:37`, `pages/src/runner.rs:11`: they describe the command line the
  exemptions match and decide no rule.

The notes also name the guide rows for the retirement: `rust/guard/guide/03-guards.md:41`, `06-guards-more.md:15` and `:23`.
Missed sites found later by a check or a review: none seen in the close-out's records.

## Duplicates

`lane_watch.rs` carries the pointer rule `lane_watchdog_watched` alone, not the owner's
`COORDINATOR_KEPT_AWAKE.watchdog_idle_wake`: citing the owner there makes the check ask that ident's Asserts of the whole stall
suite (29 cases), whose `ident.json` is out of this task's scope; filed.

## Verdicts' findings per run

| run | BROKEN findings |
|---|---|
| format1 | 18 |
| format2 | 5 |
| format3 | 1 |
| format3-new (the sort of format3) | 1 |
| format-close | 0 |

## Changes the procedure needs

None named by the source notes.
