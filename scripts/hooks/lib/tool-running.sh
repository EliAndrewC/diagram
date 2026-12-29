#!/usr/bin/env bash
# tool-running.sh [<commit>|newest|back] - THE RUNNING BUILD (F532.T33): which kept build of the tools every project's hooks and commands
# run, said, or moved to another good one. `make running-build [TO=]` runs it, and nothing else moves the build.
# PROCESS: HOOK_AND_GUARD_BRANCH.running_build_named
#
# `running`, beside `good` under TOOLS, is a link to a kept `good.<commit>/`. `good` goes on following develop, whose refresh builds each
# tip and never touches `running`; the launchers ask `tools_run` (tool-source.sh) which of the two they run. Until the first move there is no
# `running`, and every call runs `good`, as before this file. A GOOD BUILD is one develop holds, so it passed its promotion; that is kept
# whole, with its scripts; and that still starts. `running.before` is the build it was moved from, which `back` returns to; `tools_prune`
# keeps both. `running.log` has a line a move. The search and browser programs and a project's own follow by `side/running.<name>`, the newest kept one whose
# commit the running build holds; `side/before.<name>`, the one before it, is kept for `back` too.
set -uo pipefail
. "${BASH_SOURCE[0]%/*}/tool-source.sh"; declare -F tools_kept > /dev/null || . "${BASH_SOURCE[0]%/*}/tool-refresh.sh"

# running_good <clone> <commit>: true where that build may run; RUNNING_WHY says what is wrong with it
running_good() {
  local at=$TOOLS/good.$2
  RUNNING_WHY= TOOLS_WHY=
  if ! git -C "$1" merge-base --is-ancestor "$2" refs/heads/develop 2>/dev/null; then RUNNING_WHY="is not on develop, so it passed no promotion"
  elif ! tools_kept "$2"; then RUNNING_WHY="has no kept build"
  elif [ ! -e "$at/main-checkout" ]; then RUNNING_WHY="was kept without its hooks' scripts"
  else tools_passes "$at" 9>&-; RUNNING_WHY=$TOOLS_WHY; fi
  [ -z "$RUNNING_WHY" ]
}

# running_say <clone>: the build that runs, the newest good one, and the kept ones it may be moved to
running_say() {
  local run new d sha
  tools_run; tools_first "$TOOLS_RUN/commit"; run=$TOOLS_LINE; tools_first "$TOOLS/good/commit"; new=$TOOLS_LINE
  [ -n "$run" ] || { echo "running-build: no build is kept in $TOOLS"; return 1; }
  if [ "$TOOLS_RUN" = "$TOOLS/good" ]; then
    echo "running-build: ${run:0:10}, develop's newest good build; none is named, so it follows develop"
  else
    echo "running-build: $(git -C "$1" log -1 --format='%h of %cI, %s' --abbrev=10 "$run" 2>/dev/null || echo "${run:0:10}")"
    [ "$run" = "$new" ] || echo "newest good build: ${new:0:10}, $(git -C "$1" rev-list --count "$run..$new" 2>/dev/null || echo "?") commits on: make running-build TO=newest"
    tools_first "$TOOLS/running.before/commit"
    [ -z "$TOOLS_LINE" ] || echo "the one before: ${TOOLS_LINE:0:10}: make running-build TO=back"
  fi
  while IFS= read -r d; do
    sha=${d%/}; sha=${sha##*/good.}
    [ -e "$d/main-checkout" ] && [ "$sha" != "$run" ] && git -C "$1" merge-base --is-ancestor "$sha" refs/heads/develop 2>/dev/null \
      && echo "kept: $(git -C "$1" log -1 --format='%h %cI' --abbrev=10 "$sha")"
  done < <(ls -1dt "$TOOLS"/good.*/ 2>/dev/null)
  return 0
}

# running_link <target> <link>: the link swapped in one rename, so a call never finds none
running_link() { ln -sfn "$1" "$2.new" && mv -T "$2.new" "$2"; }

# running_side <clone> <commit>: `side/running.<name>` set beside the build of <commit>
running_side() {
  local b d old
  tools_side_names "$1" "$2"
  for b in "${SIDE_NAMES[@]}"; do
    while IFS= read -r d; do
      d=${d%/}; [ -x "$d/$b" ] && git -C "$1" merge-base --is-ancestor "${d##*.}" "$2" 2>/dev/null || continue
      old=$(readlink "$TOOLS/side/running.$b" 2>/dev/null)
      [ -z "$old" ] || [ "$old" = "${d##*/}" ] || running_link "$old" "$TOOLS/side/before.$b"
      running_link "${d##*/}" "$TOOLS/side/running.$b"; break
    done < <(ls -1dt "$TOOLS/side/$b".*/ 2>/dev/null)
  done
}

# running_source <clone> <commit>: that commit's Rust code, agents and guides in `source/` of its kept build, made beside and renamed whole: another
# project's packages name the tools' crates there, and its agents and guides are links to it (F532.T39). In the build that is named alone, being
# about 100 MB; kept with it while it is kept.
# PROCESS: HOOK_AND_GUARD_BRANCH.running_build_named
running_source() {
  local to=$TOOLS/good.$2 p paths=()
  [ ! -d "$to/source" ] || return 0
  while IFS= read -r p; do paths+=("$p"); done < <(git -C "$1" ls-tree --name-only "$2" -- rust .cargo clippy.toml .claude docs/instructions docs/process)
  rm -rf "$to/source.new" && mkdir "$to/source.new" || return 1
  [ -z "${paths[*]}" ] || { git -C "$1" archive "$2" -- "${paths[@]}" | tar -x -C "$to/source.new"; } || return 1
  mv -T "$to/source.new" "$to/source"
}

# running_to <clone> <commit|newest|back>: the running build moved
running_to() {
  local clone=$1 sha was= p
  case $2 in
    newest) tools_first "$TOOLS/good/commit"; sha=$TOOLS_LINE ;;
    back) tools_first "$TOOLS/running.before/commit"; sha=$TOOLS_LINE ;;
    *) sha=$(git -C "$clone" rev-parse -q --verify "$2^{commit}" 2>/dev/null) ;;
  esac
  [ -n "$sha" ] || { echo "running-build: refused - no build is '$2'; make running-build lists the kept ones" >&2; return 1; }
  running_good "$clone" "$sha" || { echo "running-build: refused - ${sha:0:10} $RUNNING_WHY; make running-build lists the kept ones" >&2; return 1; }
  [ ! -e "$TOOLS/running" ] || { tools_first "$TOOLS/running/commit"; was=$TOOLS_LINE; }
  running_source "$clone" "$sha" || { echo "running-build: refused - the source of ${sha:0:10} could not be kept beside it" >&2; return 1; }
  if [ "$sha" != "$was" ]; then
    printf '%s\n' "$clone" > "$TOOLS/good.$sha/clone"
    [ -z "$was" ] || running_link "good.$was" "$TOOLS/running.before" || return 1
    running_side "$clone" "$sha"
    printf '%s\t%s\t%s\n' "$(date -u +%FT%TZ)" "${was:--}" "$sha" >> "$TOOLS/running.log" || return 1
    # cargo asks a file's time alone: an older build's source, named again, is to read as new to what was compiled since
    find "$TOOLS/good.$sha/source" -type f -exec touch {} +
    # last, so that a move cut short is made whole by the same command again
    running_link "good.$sha" "$TOOLS/running" || return 1
    # every other project's programs are built on that build's source
    for p in "$TOOLS"/projects/*/clone; do tools_first "$p"; [ -z "$TOOLS_LINE" ] || ( tools_side_start "$TOOLS_LINE" ); done
  fi
  running_say "$clone"
}

if [ "${BASH_SOURCE[0]}" = "$0" ]; then
  tools_cargo; tools_at "$TOOLS_REAL"
  tools_first "$TOOLS/on"; clone=$TOOLS_LINE
  [ -n "$clone" ] || { echo "running-build: no shared tools are kept in $TOOLS" >&2; exit 1; }
  [ -n "${1:-}" ] || { running_say "$clone"; exit; }
  exec 8> "$TOOLS/running.lock"; flock 8
  running_to "$clone" "$1"
fi
