What a script can find in a spec is found by it before a review round is paid for.

<!-- PROCESS: SPEC_LINTED_BEFORE_REVIEW -->

The lint is `l7r-gate check spec-lint`. Any finding fails it, and it has no escape but the skip `why.md` gives under
`run_before_round`: mend the text it names. A spec is `spec.md` and the parts in its `spec/` folder.

- `figure_pointed`: a measured figure in an operative section has a research pointer in its paragraph. Needs a `tasks.md`.
- `withdrawn_gone`: text a `research.md` marks `WITHDRAWN:` stands nowhere else in the tree but where a reversal is narrated.
- `requirements_matched`: each FR is named by a success criterion; each SC names an FR or is `(spec-wide)`. Needs a `tasks.md`.
- `task_ids_defined`: each FR or SC a feature's task files cite is defined in its spec. Needs a `tasks.md`.
- `figure_keyed`: a measured figure carries `m:<key>` and states the recorded value, or is labeled where it stands.
- `unkeyed_not_reviewable`: the spec reviewer returns a passage with an unkeyed, unlabeled figure unread.
- `figures_rerun`: `make figures` runs each recorded command again; a moved count fails, a moved timing is reported.
- `run_before_round`: the lint runs in `make quick`, the static checks and the push, over the specs a change touches.
- `landed_spec_delta`: a spec directory already on main, in this folder of `specs/` or another, is judged on the findings a change adds; a new one is judged whole.
- `touched_files_whole`: a builder's checks judge the whole of each spec file touched, less what `develop` holds.
