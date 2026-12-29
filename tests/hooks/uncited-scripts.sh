# uncited-scripts.sh - sourced by the suites whose fixtures copy the real scripts/ and push: `uncited_scripts <dest>` copies them into
# <dest>/scripts/ with every process citation written as `PROCESS: NONE`, and the citation baseline's rows for them.
#
# WHY (S1933, 2026-12-26): the push's process-idents row (479 T05) judges each citation against the decision's own directory, so the
# fixtures copied those too, 111 of them, each with a list written by its own run of the gate. A decision names whatever it likes of the
# real tree, which a fixture lacks: each new name refused every push of the suites until the fixture was given that thing as well (repairs
# r315, r341, r545, 485 T165, 495 T85, 498 T35), and test-sync-with-main.sh stood red from 2026-12-22 for one agent's file. The row
# itself is tested by its own crate and run over the real tree by every push; a fixture's push needs only to pass it.
# The baseline's rows go with the scripts: a setting with no citation passes on them alone (repair r315).
uncited_scripts() {
  local dest=$1 top
  top=$(cd "$HERE/../.." && pwd)
  mkdir -p "$dest/scripts" "$dest/.settings" && cp -r "$top/scripts/." "$dest/scripts/" || return 1
  # the project's own lists: the gate hands their verbs to its programs (532 T97), and answers none of them without the list
  cp -r "$top/.settings/project" "$dest/.settings/" || return 1
  # the registry of tools, which the gate run in the fixture reads
  mkdir -p "$dest/rust/gate/crates/checks" "$dest/rust/gate/crates/process_checks" && cp "$top/rust/gate/crates/checks/tool-registry.json" "$dest/rust/gate/crates/checks/" || return 1
  # the project's own checks (532 T64), each a program a fixture does not hold: listed as passing, since each is tested by its own crate and
  # run over the real tree by every push. With no list the push named the first of them an unknown check, 48 cases red (S2834)
  mkdir -p "$dest/.settings/project" && sed -nE 's/^([a-z-]+) = .*/\1 = "true"/p' "$top/.settings/project/checks.toml" > "$dest/.settings/project/checks.toml" || return 1
  # and the landing's cohort, whose refusal the gated cases are of: the program itself, by the real tree's launcher
  sed -nE "s|^cohort = \"|&$top/|p" "$top/.settings/project/landing.toml" > "$dest/.settings/project/landing.toml" || return 1
  grep -rlZE 'PROCESS: *`?[A-Z]' "$dest/scripts" "$dest/.settings/project" | xargs -0 -r sed -i -E 's/PROCESS: *`?[A-Z][A-Z0-9_]+[A-Za-z0-9_.,` ]*/PROCESS: NONE /'
  grep -E '"file": ?"scripts/' "$top/rust/gate/crates/process_checks/process-citation-baseline.jsonl" > "$dest/rust/gate/crates/process_checks/process-citation-baseline.jsonl" || [ $? = 1 ]   # 1: no row for scripts/; a file that cannot be read or written fails the fixture (S1902)
}
