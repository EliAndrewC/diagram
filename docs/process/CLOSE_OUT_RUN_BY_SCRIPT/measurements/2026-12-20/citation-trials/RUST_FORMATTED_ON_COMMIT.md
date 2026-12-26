# Conversion trial 9 figures: feature 495 T62, ident RUST_FORMATTED_ON_COMMIT (UTC, 2026-12-20)

Method as `LIVE_RUN_NOT_ABANDONED.md`'s: agents only, the main session's turns left out except the one run of the workflow; tokens are fresh
input + cache read + output, as `make spent` prints them.

| | min | turns | fresh | cache read | output | total tokens |
|---|---|---|---|---|---|---|
| Builder (93bb595f, b1) | 26.8 | 30 | 218,294 | 4,981,412 | 39,451 | 5,239,157 |
| Close-out (wf_acf6618e-f52, 20 agents) | 16.7 | 66 | 339,969 | 952,761 | 45,215 | 1,337,945 |
| **Total working** | 43.5 | 96 | 558,263 | 5,934,173 | 84,666 | 6,577,102 |

Minutes of the close-out are the sum of its agents' transcripts, as in trial 8's file. The wall clock below holds about 5 h in which
the close-out waited for 495 T65 to reach develop.

- Wall clock: 344.3 min, 2026-12-20T01:42:21Z to 07:26:41Z.
- Builder (BUILDER-BRIEF 495 T62, transcript 93bb595f, tree b1, 01:42:36Z to 02:09:26Z, 26.8 min): 30 calls, fresh 218,294, cache read
  4,981,412, output 39,451, total 5,239,157. No fix round of its own: the format findings were applied by verdict-apply and fix-reader.
- Close-out dispatches (wf_acf6618e-f52, 19 agents, by agent type; total tokens): close-out-runner 13 agents, 448,186 (the figures step
  counted as it stood, 162,856); fix-reader 1, 273,487; verdict-apply 2, 265,061; process-format 2, 79,663; process-drift 1, 53,551.
  All 19: 1,119,948. Stages that fell back to general-purpose (485 T145): none.
- Sites: from `495-T62-sources.md`. Cited now: hooks_path.rs header and `set()`; setup-dev-env.sh's core.hooksPath step; static-run.sh's
  `rust format --check` step; tests/hooks_path.rs's one test and test-pre-commit.sh's eight cases. Left uncited for 495 T65: the seven of
  scripts/git-hooks/pre-commit (a file with no extension takes no comment line under the hand-in's scope check). Left uncited: scripts/CLAUDE.md:16,
  docs/process/audits/format-check-kept.md, constitution.md lines 1194, 2293, 2370, fmtfile.rs, land's carry/taken.rs and pull_stubs.rs
  (--no-verify), builder_tree.rs:606, test-setup-dev-env.sh cases 1 and 2. Duplicates: none. Filed: 495 T65.
- Verdicts' findings per run: format run 1, 7 (no_duplication 2, task_share_thresholds 1, reasons_sourced 2, scope_and_reason 2); run 2, 0.
  Facts reader on run 1: 4 findings completed. Drift run 1: 12 claims, 12 IN-STEP.
- Main-session turns: 1 (the workflow).
