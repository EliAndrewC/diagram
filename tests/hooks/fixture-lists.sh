# fixture-lists.sh - sourced by the gate suites (S3176). A fixture is a repository of its own: it is told what this project says of
# itself, and its programs are asked of this project's tree, for which alone a build is kept.
. "$(dirname "${BASH_SOURCE[0]}")/makefile.sh"  # project_copy, of the tools'
# under_make, of the tools', its make standing in this project's tree: an operation asks for a make of the tree it answers for
# PROCESS: EVERYTHING_RUNS_THROUGH_MAKE.run_under_make
. "$(dirname "${BASH_SOURCE[0]}")/under-make.sh"
UNDER_MAKE_AT="${KARO_PROJECT_TREE:?}/tests/hooks"
# the tools a gate under test takes: these, by name, since a split suite has another HOME, under which no running build stands
export KARO_SCRIPTS; KARO_SCRIPTS=$(cd "$(dirname "${BASH_SOURCE[0]}")/../../scripts" && pwd)
# fixture_lists DIR, a git tree
fixture_lists() {
  local here gates w; here=$(dirname "${BASH_SOURCE[0]}")
  gates=$(cd "$here/../../scripts/gates" && pwd) && w=$(git -C "$1" rev-parse --absolute-git-dir)/project-gate.sh || return 1
  project_copy "$here/../.." "$1" || return 1
  printf '#!/usr/bin/env bash\nKARO_PROJECT_TREE=%q exec %q "$@"\n' "${KARO_PROJECT_TREE:?}" "$gates/karo-gate.sh" > "$w" && chmod +x "$w" &&
    sed -i "s|$gates/karo-gate.sh|$w|g" "$1"/.settings/project/*.toml
}
