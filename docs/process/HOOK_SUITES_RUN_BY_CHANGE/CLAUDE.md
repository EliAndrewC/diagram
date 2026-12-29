Every guard has a suite that runs, and a change runs again only the suites it can affect, side by side

- `suite_on_no_roster_refused`: every guard has a suite, and every suite is on the roster of `make hooks-test`. A guard with no suite, or a
  suite that no name on the roster runs, fails the run, and the message names the fix. No escape.
- `affected_alone`: `make hooks-test` skips a suite that went green on the content it depends on now. A change that reaches no suite
  runs none, and a full gate then skips the whole target (`PUSH_NEEDS_GREEN_GATE.hooks_test_skipped`). `HOOKS_ALL=1` runs every
  suite; `SUITE=<guard>` runs that guard's. A lane's fix-up attempt also skips the suites `CHECKS_RERUN_ONLY_WHAT_CHANGED` keeps.
- `unread_variable_refused`: `make hooks-test` given a variable it does not read (`HOOKS_ONLY=`) runs nothing and names `SUITE=<guard>`.
  Under another make, only a `HOOKS_` name is judged. No escape.
- `derived_from_code`: what a suite depends on is worked out from code, through every helper it reaches, never listed by hand. A name
  in a comment or a docstring does not count.
- `doubt_runs_it`: a dependency that may be there counts as one. `sync-with-main.sh`'s suite is held to all of `scripts/` and the
  `Makefile`.
- `read_when_green`: a suite recorded as it went green is skipped while every file it read then is unchanged, whatever the derivation says.
- `derivation_tested`: `karo-guard deps --check`, a step of `make static`, holds the derivation, its shared helpers' reach too, to the real tree.
- `green_kept_by_content`: a suite's last 6 greens are kept (a GUESS), each by its content. One whose files changed before it ended
  keeps none.
- `own_hook_at_tier`: `make hooks-changed`, the correctness tier's run, runs the suites of the hooks whose own sources changed since
  `develop`, and skips one of them only on a green of the tier's own. `HOOKS_NAMED=<guard>,...` adds suites.
- `suites_in_parallel`: up to 8 suites run at once. One that fails only beside others is run alone, never retried.
- `long_suite_split`: a suite past about 20 s (a GUESS) may be split into shards, kept where the whole run gets shorter. It is no gate.
