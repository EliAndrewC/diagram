A guard file is edited only with its reason stated

- `reason_stated`: an Edit or Write of a guard file with no reason is refused. The reason, two words and eight characters or more,
  comes first by `make guard-edit FILE=<the file> WHY="<reason>"`, or stands in the edit's own text as `GUARD_EDIT_OK: <reason>`;
  a marker the replaced text already held does not count.
- `files_held`: the guard files, by name: any `Makefile`, the files the root one includes, `scripts/make/*.mk`,
  `scripts/**/*-hooks.sh`, `.claude/settings.json`, `tests/rolls.py`,
  `.settings/switches.toml`, `.settings/project/guards.toml`, `rust/gate/crates/trials/work-budget.json`, the sources and
  manifests of the crates under `rust/guard/` and of the project's own guards and the libraries they judge by (`guards` and `guard-libraries` in `.settings/project/names.toml`), `scripts/hooks/karo-guard.sh`, `karo-kept.sh` and `karo-hook`. The guards' tests and suites are free.
- `scratch_free`: such a name under `/tmp`, `$TMPDIR` or the sweep's `.git/karo-tmp-kept` is free, unless its real path is in a project tree or in a git worktree of one,
  or the shell command writing it names `CDPATH` or `worktree add`.
- `builders_source_at_hand_in`: a guard's source under `rust/guard/`, the root Makefile and `scripts/make/*.mk` in a builder's tree of the pool are written freely, by a shell or the Edit
  tool, and their reason is asked once: `make builder-done` refuses them with no `GUARD="<reason>"`, and `make builder-checks` names the files beforehand. Every other guard file is held there too.
- `permit_an_hour`: a permit covers the one file it names for 60 minutes. It is refused for a file that is no guard file, for a
  short reason and for a file in no repository.
- `makefile_permit_only`: the root Makefile, and each file it includes, takes a permit alone (none in a builder's tree); an edit adding the marker is refused, there too, and
  the file holds none.
- `budget_by_its_targets`: `make guard-edit` refuses `work-budget.json`; its refusal names the budget targets that write it.
- `told_on_read`: a Read of a guard file says beforehand what an edit of it needs.
- `shell_route`: a shell command's write of a guard file is refused on the same list; `EVERYTHING_RUNS_THROUGH_MAKE` holds that guard.
  A git command that removes, renames or puts one in place passes under that file's permit.
- `script_judged_after`: a guard file that a script changed, deleted or committed, or a write whose files the command does not name (a
  `sed -i` over a search's list, an archive unpacked, a patch applied), is told after the command, where the command, a permit
  or the commit's message gives no reason. It is put back, or its reason stated then by `make guard-edit`. The trees looked at are the one
  the command starts in and those it or its script names.
