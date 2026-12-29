A settings record missing from a tree of this project is reported as missing, never read as a setting nobody made

A settings record here is a file of `.settings/` holding what someone set, empty where all stands at its default: `switches.toml`, `step-back.toml`, `builder-policy.toml`; and in `project/`, the project's
own names (`names.toml`) and its lists of the programs it hands over.

- `never_read_as_unset`: a reader that finds no record in a tree of this project (one holding `rust/Cargo.toml`) refuses, or leads its
  answer with one sentence from `karo_project::settings::missing`: the file, the build that looked for it, and the commands that restore it
  or build develop's tools again.
  Instead: restore the file where it was deleted; where the tree's layout moved it, build develop's tools again. In any other
  directory, such as a test's scratch tree, a missing record reads as unset and nothing is said.
- `program_unstarted_said`: a program that the project lists and that cannot be started, or ends before it answers, is said by its name, its
  line and its list, never taken as passed (`karo_os::listed`). The others of its list are started all the same.
  Instead: mend the line in the list, or put the program back.
- `guard_unanswered_said`: a guard that the project lists (`guards.toml`) and that gives no answer is told to the agent once a session, logged
  each time as `failed-open`, and the call goes on. A list that the tree itself holds and that does not parse, or has a line of no event guards are asked at, refuses the tree's calls.
  Instead: mend the list with Edit; the call that names its file passes. Escape: `LISTED_OK="<reason>"` in a Bash command.
- `rule_kept_meanwhile`: a reader that must still answer takes the state that keeps its rule in force, and the port switch the state last
  committed. So the step-back stays on, research reads `open`, and `make switches` shows the claims switch at `clean`.

No escape opens any other of these rules. A guard that refuses on a missing record keeps its own escape, as `RESEARCH_WAITS_ON_SWITCH` says of its.
