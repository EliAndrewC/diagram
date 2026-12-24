A change runs again only the guard suites it can affect, side by side

- `affected_alone`: `make hooks-test` skips a suite that went green on the content it depends on now. A change that reaches no suite
  runs none. `HOOKS_ALL=1` runs every suite; `SUITE=<guard>` runs that guard's.
- `derived_from_code`: what a suite depends on is worked out from code, through every helper it reaches, never listed by hand. A name
  in a comment or a docstring does not count.
- `doubt_runs_it`: a dependency that may be there counts as one. `sync-with-main.sh`'s suite is held to all of `scripts/` and the
  `Makefile`.
- `read_when_green`: a suite recorded as it went green is skipped while every file it read then is unchanged, whatever the derivation says.
- `derivation_tested`: tests hold the derivation to the real tree, so that it cannot quietly miss a dependency.
- `green_kept_by_content`: a suite's last 6 greens are kept (a GUESS), each by its content, so trees do not undo each other's.
- `own_hook_at_tier`: `make hooks-changed`, the correctness tier's run, runs the suites of the hooks whose own sources changed since
  `develop`, and skips one of them only on a green of the tier's own. `HOOKS_NAMED=<guard>,...` adds suites.
- `suites_in_parallel`: up to 8 suites run at once. One that fails only beside others is run alone, never retried.
- `long_suite_split`: a suite past about 20 s (a GUESS) may be split into shards, kept where the whole run gets shorter. It is no gate.
