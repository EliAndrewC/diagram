A number set in the tooling names the process decision it follows, and the value that decision records is the code's

Held by `karo-gate check process-idents`, in `make quick` and at the push.

- `new_setting_cites`: a numeric setting of the tooling, added or changed, carries a comment `PROCESS: <IDENT>.<rule>`
  (`DECISION_RECORDED_WHERE_MADE.changed_exit_cites_rule` refuses the bare ident), or `PROCESS: GUESS` where no decision stands for it
  yet, or `PROCESS: NONE` where no decision lies behind it. One with no marker is refused. The marker opens a comment line of its own just
  above the setting, or a comment on its line. One marker carries every setting on its line, and a default read at several places in a
  file is one setting, marked at any one of them.
  - A setting is a `const` or `static` holding a number in `rust/gate/`, `rust/guard/` or the project's own tools (the list `tools` of `.settings/project/names.toml`), tests apart, and in the `Makefile` or under
    `scripts/` a whole line `NAME=<number>` or a default `${NAME:-<number>}`.
- `old_settings_baseline_shrinks`: a setting that stood unmarked when the rule came passes while
  `rust/gate/crates/process_checks/process-citation-baseline.jsonl` lists it. The list only shrinks: a line added is refused, unless the check has newly
  come to read a setting that stood unmarked at the merge base. A line whose setting now has its marker, has changed or is gone is refused
  too. Instead: mark the setting, then run `scripts/gates/karo-gate.sh check process-idents --prune`.
  - A listed setting moved to another file, or renamed in its own, its number unchanged, keeps its line.
- `stated_value_matches_code`: a value in a decision's `ident.json` whose `at` names a setting is refused where the code's number differs.
  Instead: measure again and record it, or set the code to the value. Where the setting holds several numbers, `at` ends in `#<n>`,
  the one meant, or is refused.

No rule has an escape.
