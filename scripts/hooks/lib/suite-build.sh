# suite-build.sh - A SHELL SUITE WAITS FOR NO COMPILE OF THE TOOLS (516), sourced by `karo-gate.sh` and `karo-guard.sh` where they would
# else build. WHY: about 50 suites call the tree's real launchers, and a tree at a staging newer than the kept builds compiled the
# tools for them: on 2026-12-23 three suites of a shell edit stood over 12 minutes each in line for a compiler token.
# KARO_SUITE_BUILD=own builds the tree's own, as `make hooks-test` whole does, but no tool a builder's task left
# unchanged (`tools_spare_build`); `kept` is a call made for suites and not under one
# (hookrun.sh's), and the one a fixture's seam does not turn away.
# PROCESS: TOOL_BUILD_SHARED_BY_CONTENT.suite_waits_no_compile

# suite_engine <name>: TOOLS_BIN, the tool store's newest build of an engine (building-maps, hamlet), of which no shared build is
# kept. The store records no commit, so TOOLS_SHA is empty: always other code
suite_engine() {
  TOOLS_SHA= TOOLS_BIN=
  case $1 in karo-gate|karo-rust|karo-guard) return 1 ;; esac
  TOOLS_BIN=$(ls -1t "$TOOLS/store/$1".*/"$1" 2>/dev/null | head -n 1); [ -n "$TOOLS_BIN" ]
}

# suite_kept <tree> <name> <stamp> <seams> <path>...: SUITE_BIN, the kept build of <name> nearest HEAD that HEAD holds, for a call under a
# tests/hooks/test-*.sh; false where the launcher builds: the tree's own work is under the <path>s <name> is built from (an
# uncommitted edit, or a commit on neither staging nor develop) - in a builder's tree, under the tool's OWN code for the call's words
# (SUITE_WORDS, the launcher's; `tools_own`) alone, an edit of a crate it only builds on being promotion's to try - or
# none kept (the correctness tier's tree asks for an engine alone: it runs develop's kept tools, `tools_which`, and builds the engine its
# snapshot holds). The answer is kept in <stamp> for the suite's later calls. KARO_SUITE_OTHER, a file made where the build is of other code
# than the tree's, tells hookrun.sh to stamp nothing: a stamp would hold the suite green for the run that judges the tree's own.
# SUITE_BY is that outermost suite, <pid>.<start>, which a build made for it ends with (GUARD_EDIT_OK: 527 T01, `run_watch` in karo-guard.sh).
# SUITE_RUN is set for any suite's call: the launcher then takes no kept build that leaves out the tree's edits (489 T66).
suite_kept() {
  local tree=$1 name=$2 stamp=$3 seams=$4 p=$$ s a key= was= bin=
  shift 4
  SUITE_BIN=
  case ${KARO_SUITE_BUILD:-} in own) SUITE_RUN=1; return 1 ;; kept) p=1 ;; *) [ -z "$seams" ] || return 1 ;; esac
  # the outermost suite above this process, by its pid and start
  while [ "$p" -gt 1 ] && read -r s 2>/dev/null < "/proc/$p/stat"; do
    read -r -a s <<< "${s##*) }"; a=(); mapfile -d '' -n 2 a 2>/dev/null < "/proc/$p/cmdline"
    case ${a[0]:-}:${a[1]:-} in *bash:*tests/hooks/test-*.sh|*bash:test-*.sh|*bash:./test-*.sh) key=$p.${s[19]} ;; esac
    p=${s[1]}
  done
  [ -n "$key" ] || [ "${KARO_SUITE_BUILD:-}" = kept ] || return 1
  SUITE_RUN=1 SUITE_BY=$key # PROCESS: NONE
  declare -F tools_newest > /dev/null || . "${BASH_SOURCE[0]%/*}/tool-source.sh"
  tools_cargo; tools_at "$TOOLS_REAL"; tools_clone_of "$tree"
  local own=("$@")
  if tools_builder_tree "$tree"; then
    tools_own "$name" "${SUITE_WORDS[@]}"; own=("${TOOLS_OWN_IN[@]}"); s=${own[0]}; stamp=$stamp.${s//[!a-z0-9_]/-}
  fi
  [ -z "$key" ] || { [ -r "$stamp" ] && read -r was bin < "$stamp" && [ "$was" = "$key" ]; } || bin=
  if [ -z "$bin" ]; then
    bin=own
    if [ -n "$TOOLS_CLONE" ] && ! tools_check_tree "$tree" && ! tools_own_work "$tree" "${own[@]}" \
      && { tools_newest "$tree" "$name" "$TOOLS_CLONE" || suite_engine "$name"; }; then
      bin=$TOOLS_BIN
      [ -z "${KARO_SUITE_OTHER:-}" ] || tools_unedited "$tree" "$TOOLS_SHA" "$@" || : > "$KARO_SUITE_OTHER"
    fi
    [ -z "$key" ] || { mkdir -p "${stamp%/*}" && echo "$key $bin" > "$stamp"; }
  fi
  [ -x "$bin" ] && SUITE_BIN=$bin
}

# suite_guard_said <tree> <guard> <target> before|after: which guard <guard>'s suite runs in a builder's tree, for the lines of `<target>`
# (hookrun.sh --suite). `before` says that the tree's own is built, ahead of a compile that can outlast the call; `after` that the
# wordings were the kept guard's while the tree edits guard code outside the guard's own files, which no run here builds for unasked
# (the GM, 2026-12-23: an edit of a shared library rebuilds no tool in a builder's tree). WHY (S24): 524 T88's run was cut at 170 s
# with one line written, that of `messages store`, a kept build's, and read as its changed wordings judged on the old guard.
# PROCESS: TOOL_BUILD_SHARED_BY_CONTENT.suite_waits_no_compile
suite_guard_said() {
  local tree=$1 guard=$2 target=$3 own= way
  declare -F tools_own > /dev/null || . "${BASH_SOURCE[0]%/*}/tool-source.sh"
  tools_builder_tree "$tree" || return 0
  # the command that judges it is named only to a task that changed the guard's own code: for any other the launcher passes the setting over
  # PROCESS: TOOL_BUILD_SHARED_BY_CONTENT.unchanged_tool_not_built
  way="promotion judges it: a change of rust/guard/shared alone builds no guard here"
  # ESCAPE RECORDED ELSEWHERE: OWN_BUILD_OK
  if [ -n "${OWN_BUILD_OK:-}" ] || tools_code_edited "$tree" karo-guard; then
    [ "${KARO_SUITE_BUILD:-}" != own ] || return 0
    way="to judge it: KARO_SUITE_BUILD=own make $target SUITE=$guard"
  fi
  tools_own karo-guard --only "$guard"
  ! tools_own_work "$tree" "${TOOLS_OWN_IN[@]}" || own=1
  case $4$own in
    before1) printf "%s: this tree changes the code of %s itself, so its suite runs the guard built from this tree, compiled first where it is not yet; cut short, run the same command again at once and that build goes on\n" "$target" "$guard" ;;
    after) ! tools_own_work "$tree" rust/guard ':(exclude)*tests*' ':(exclude)*.md' \
      || printf "%s: the suite of %s ran the kept guard, so a wording this tree changes outside that guard's own files is not judged here\n  %s\n" "$target" "$guard" "$way" ;;
  esac
}
