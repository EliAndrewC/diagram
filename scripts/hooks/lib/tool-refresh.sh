# scripts/hooks/lib/tool-refresh.sh - THE REFRESH OF THE SHARED TOOLS, `tool-source.sh`'s second half, sourced by it alone (split from it by 502
# T38 at the 1,000-line bar): the wait for a refresh, when one gives way, the build of develop's tip, and which builds are kept.
# `tool-source.sh`'s header holds the layout under TOOLS and what is built when; its functions and run-as-script ends call these, and
# these call its readers (`tools_develop`, `tools_first`) and use their caller's names (`clone`, `sha`, `dir`) where they say so.
#
# THE LANE NEVER WAITS BEHIND A BACKGROUND REFRESH (502 T38). WHAT `lock` GUARDS: `src/` and its index, `target/`, and the swap of `good` -
# one checkout and one cargo at a time - so a waiter cannot build beside its holder, only after it. WHY: check-3583 moved develop at
# 2026-12-22T18:31:30Z and promotion's runner then stood 981.9 s in `flock -w 1800` on it. The holder was a refresh a builder's gate call
# had started at 18:27:13Z, at the builder's niceness, which no process here may lower again: it built db82356bb5, which develop had left
# at 18:29:27Z, to its end at 18:41:39Z, then develop's new tip to 18:47:50Z. So a refresh of develop ENDS AT ITS NEXT CRATE, the crates it
# finished kept in `target/`, in two cases (`tools_gives_way`):
# - a runner's query waits (`lane-wait` held, naming the commit it wants and its niceness) and this refresh builds another program, or
#   builds that one at a worse niceness: it exits 75 and the query, next at the lock, builds on from those crates. One
#   building the wanted program at the query's own niceness - the one promotion starts as it moves develop - goes on;
# - develop has left its commit for one whose tool sources differ: it takes the new tip at once. ONCE IN A ROW: the build after such a cut runs
#   to its end, or a develop that moves faster than a build ends would never get one.
# HOW IT ENDS THERE: `tools_watch` asks each second and writes `give-way`; the compiler wrapper `rustc-yield` (`tools_yielding`) starts no
# further crate once that stands, and cargo ends after the ones under way.

# tools_wait <clone> <lib>: the refresh of develop's tip run in the foreground under the lock, waited for up to KARO_TOOLS_WAIT_SECS. A
# RUNNER'S QUERY (`KARO_GATE_TOOLS`) takes the lock over (502 T38, the header): it holds `lane-wait` from here to its end, its commit and
# niceness written there, and its own refresh gives way to no other. The lock is asked a second at a time, for develop's tip as it then
# stands; a refresh that gave way exits 75, as `flock -E 75` does where the lock is held.
tools_wait() {
  # PROCESS: GUESS - half an hour at most, the bound the wait had before 502 T38, unmeasured
  local clone=$1 lib=$2 end=$((SECONDS + ${KARO_TOOLS_WAIT_SECS:-1800})) wfd= mine= at lane=()
  [ -n "${KARO_GATE_TOOLS:-}" ] && lane=(KARO_TOOLS_LANE=1)
  while at=$SECONDS; [ "$at" -lt "$end" ]; do
    if [ -n "${lane[*]}" ]; then
      [ -n "$wfd" ] || { exec {wfd}<> "$TOOLS/lane-wait"; } 2>/dev/null || wfd=
      # (another runner's query may hold it: that one's stands for both, and it is asked for again each second)
      [ -z "$wfd" ] || [ -n "$mine" ] || { flock -n "$wfd" && mine=1; }
      [ -z "$mine" ] || printf '%s %s\n' "$TOOLS_WANT" "$(nice)" > "$TOOLS/lane-wait"
    fi
    (
      [ -z "$wfd" ] || exec {wfd}>&-
      exec env "${lane[@]}" KARO_TOOLS_DIR="$TOOLS" flock -E 75 -w 1 "$TOOLS/lock" bash "$lib" refresh "$clone" "$TOOLS_WANT"
    ) >> "$TOOLS/build.log" 2>&1
    [ $? -eq 75 ] || break
    [ "$SECONDS" -gt "$at" ] || sleep 1  # one that gave way at once is not asked again at once
    tools_develop "$clone"; [ -n "$TOOLS_WANT" ] || break
  done
  [ -z "$mine" ] || : > "$TOOLS/lane-wait"
  [ -z "$wfd" ] || exec {wfd}>&-
  return 0
}

# tools_alike <sha> <other>: true where the two commits build the same programs (`tools_quiet`), the last answer kept (a wait asks it each
# look). <sha> is still being built, so the list is the good build's: a file new to the programs since then is missed, and costs the end
# of a build that could have been cut; what is kept is decided by `tools_adopt`, on the finished build's own list
tools_alike() {
  [ "$1" != "$2" ] || return 0
  if [ "${TOOLS_ALIKE_OF:-}" != "$1 $2" ]; then
    tools_quiet "$clone" "$TOOLS/good/compiled" "$1" "$2" "${TOOLS_SOURCES[@]}"; TOOLS_ALIKE=$? TOOLS_ALIKE_OF="$1 $2"
  fi
  [ "$TOOLS_ALIKE" -eq 0 ]
}

# tools_lane_waits <sha>: true where a runner's query waits for the tools and this refresh of <sha>, not its own, stands in its way: the
# query wants another program, or this one is built at a worse niceness than the query's
tools_lane_waits() {
  local want= at=
  [ -z "${KARO_TOOLS_LANE:-}" ] && [ -s "$TOOLS/lane-wait" ] || return 1
  flock -n -s -E 75 "$TOOLS/lane-wait" true 2>/dev/null; [ $? -eq 75 ] || return 1
  read -r want at < "$TOOLS/lane-wait"
  [ -n "$at" ] || return 1  # not yet said
  : "${TOOLS_NICE:=$(nice)}"
  ! tools_alike "$1" "$want" || [ "$TOOLS_NICE" -gt "$at" ]
}

# tools_gives_way: in tools_build's names, true where the refresh is to end at its next crate (the header), TOOLS_GAVE saying to what:
# `lane`, or the sha of the tip that took its commit's place
# PROCESS: TOOL_BUILD_SHARED_BY_CONTENT.refresh_gives_way
tools_gives_way() {
  TOOLS_GAVE=
  if tools_lane_waits "$sha"; then TOOLS_GAVE=lane; return 0; fi
  [ -z "${TOOLS_TO_END:-}" ] || return 1
  tools_develop "$clone"
  [ -n "$TOOLS_WANT" ] && ! tools_alike "$sha" "$TOOLS_WANT" || return 1
  TOOLS_GAVE=$TOOLS_WANT
}

# tools_watch <pid>: `tools_gives_way` asked each second while <pid>, the refresh, lives, its answer written to `give-way` once
# (its pause is a read that no one answers: a `sleep` would outlive it, the refresh's lock in its hands)
tools_watch() {
  local pause
  exec {pause}<> <(:)
  while [ -d "/proc/$1" ]; do
    tools_gives_way && { printf '%s\n' "$TOOLS_GAVE" > "$dir/give-way"; return 0; }
    # PROCESS: GUESS - a second between two looks, unmeasured
    read -r -t "${KARO_TOOLS_LOOK_SECS:-1}" -u "$pause"
  done
}

# tools_yielding: `rustc-yield` in <dir>, the refresh's own copy (a pool tree's file may go as its tree is handed out). It refuses CARGO'S OWN
# COMPILE OF A CRATE alone (`CARGO_CRATE_NAME`): a refused `rustc -vV` cargo would keep as rustc's answer, and a build script's own try of
# the compiler as a feature it lacks
tools_yielding() {
  local text='#!/usr/bin/env bash
[ -z "${CARGO_CRATE_NAME:-}" ] || [ ! -e "$KARO_TOOLS_GIVE_WAY" ] || { echo "l7r-tools: $CARGO_CRATE_NAME not begun, the refresh gives way (502 T38)" >&2; exit 1; }
exec "$@"'
  rm -f "$dir/give-way"
  [ -x "$dir/rustc-yield" ] && [ "$(< "$dir/rustc-yield")" = "$text" ] && return 0
  printf '%s\n' "$text" > "$dir/rustc-yield" && chmod +x "$dir/rustc-yield"
}

# tools_cargo: TOOLS_CARGO, the cargo the refresh runs, and TOOLS_REAL, the account's home - resolved as karo-gate.sh resolves its
# own (464 T105): the seam `KARO_TOOLS_CARGO`, else the account's ~/.cargo/bin/cargo, else PATH's. The account's home is the passwd
# entry's (`KARO_TOOLS_HOME`, a test seam), never $HOME: a refresh started from a process with another HOME and no ~/.cargo/bin on
# PATH ran PATH's `cargo` and failed ('env: cargo: No such file or directory', exit 127, build.log 2026-11-30T04:27:02Z), so the
# tools stayed behind develop.
# THE ACCOUNT'S OWN TOOLS TAKE NO SEAM (526 T40): both seams are dropped where the tools directory named is the account's. A suite's shard
# with a stand-in home ran the real Makefile, whose first call of karo-gate.sh finds the account's tools by the passwd entry and started
# their refresh with the shard's cargo, gone by then (exit 127, build.log 2026-12-24T18:43:23Z): develop's tools stood failed for 10 minutes
tools_cargo() {
  local _ _u home= at
  while IFS=: read -r _ _ _u _ _ at _; do [ "$_u" = "$UID" ] && { home=$at; break; }; done < /etc/passwd
  [ -n "$home" ] || home=$(getent passwd "$UID" | cut -d: -f6)
  [ "${KARO_TOOLS_DIR:-}" != "$home/.cache/l7r-tools" ] || unset KARO_TOOLS_HOME KARO_TOOLS_CARGO
  TOOLS_REAL=${KARO_TOOLS_HOME:-$home}
  TOOLS_CARGO=${KARO_TOOLS_CARGO:-}
  [ -n "$TOOLS_CARGO" ] || { [ -x "$TOOLS_REAL/.cargo/bin/cargo" ] && TOOLS_CARGO="$TOOLS_REAL/.cargo/bin/cargo" || TOOLS_CARGO=cargo; }
  return 0
}

# THE TWO TARGETS STAND ON THE EXTERNAL DRIVE, the kept programs never (S2854): cargo's own state in them is most of what the tool builds
# write, and a write on the laptop's image waited 62 ms against 1.5 there. A call runs `good.<commit>` or `side/<name>`, on the image, so an
# unplugged drive stops no call; the next build takes an empty folder on the image, one full rebuild, and so does one it is lost under.
# PROCESS: BUILD_CACHE_OUTLIVES_CONTAINER.tool_targets_outside

# tools_drive: DRIVE_AT, the tools' folder on the external drive; empty where `builds-outside` is `none`, or the drive is not there: no
# marker, or a small file written there does not read back once synced (as `builds_outside::there`)
tools_drive() {
  local knobs at tried
  DRIVE_AT=
  tools_first "$TOOLS/on"
  knobs=$(cat "$TOOLS_LINE/.settings/knobs.json" 2>/dev/null) || return 0
  [[ $knobs =~ \"builds-outside\":[^}]*\"default\":\ *\"([^\"]+)\" ]] && [ "${BASH_REMATCH[1]}" != none ] || return 0
  [[ $knobs =~ \"builds-outside-at\":[^}]*\"default\":\ *\"([^\"]+)\" ]] || return 0
  at=${BASH_REMATCH[1]} tried=$at/.karo-drive-tried-$BASHPID
  [ -f "$at/.karo-drive-present" ] || return 0
  if { echo tried > "$tried" && sync "$tried" && [ "$(< "$tried")" = tried ]; } 2>/dev/null; then DRIVE_AT=$at/l7r-tools; fi
  rm -f "$tried" 2>/dev/null
  return 0
}

# tools_target <folder>: <folder>, a target under TOOLS, made ready for a build: a link to its place on the drive, else a plain folder. One
# changed over starts empty: what an unplugged drive last took may be half written. Run under the lock of the build that writes there
tools_target() {
  local at=$1 to
  rm -rf "$at.old"
  tools_drive; to=$DRIVE_AT/${at#"$TOOLS"/}
  if [ -z "$DRIVE_AT" ]; then
    # a link of ours, or one that leads nowhere, gives way; another's to a folder that stands is its maker's to move
    [ ! -L "$at" ] || { [ -d "$at/" ] && [[ $(readlink "$at") != */l7r-tools/"${at#"$TOOLS"/}" ]]; } || rm -f "$at"
    mkdir -p "$at"
  elif [ "$(readlink "$at")" != "$to" ] || [ ! -d "$to" ]; then
    rm -rf "$to"; mkdir -p "$to" || return 1
    if [ -L "$at" ]; then rm -f "$at"; elif [ -e "$at" ]; then mv -T "$at" "$at.old" || return 1; fi
    mkdir -p "${at%/*}"; ln -s "$to" "$at" || return 1
    rm -rf "$at.old"
    echo "l7r-tools: $at stands on the external drive now, empty"
  fi
}

# tools_target_lost <folder>: true where a build failed because the drive under <folder> went away; a plain folder stands there then
tools_target_lost() {
  [ -L "$1" ] || return 1
  tools_drive; [ -z "$DRIVE_AT" ] || return 1
  [[ $(readlink "$1") == */l7r-tools/* ]] || return 1
  tools_target "$1"
  echo "l7r-tools: the external drive went away under the build, which begins again in $1 on the laptop"
}

# tools_kept <sha>: true where <sha>'s kept build stands whole (`clone` is written last)
tools_kept() { [ -x "$TOOLS/good.$1/karo-rust" ] && [ -e "$TOOLS/good.$1/clone" ]; }

# tools_passes <directory>: the guard and the gate there run; TOOLS_WHY says which does not
tools_passes() {
  if ! "$1/karo-guard" --self-check < /dev/null > /dev/null 9>&-; then TOOLS_WHY="failed karo-guard --self-check"
  elif ! "$1/karo-gate" --version < /dev/null > /dev/null 9>&-; then TOOLS_WHY="failed karo-gate --version"
  fi
}

# what of a commit the hooks run
TOOLS_SHELL=(scripts Makefile research/blocked-domains.json)

# PROCESS: HOOK_AND_GUARD_BRANCH.shell_from_develop
# tools_shell <clone> <sha> <directory>: develop's <sha>'s own scripts kept in <directory>, a kept build, for the hooks to run
# (`scripts/hooks/karo-hook`, and the guards by rust/guard/shared/base/src/kept_tree.rs): `scripts/` whole, the recipes of another
# project starting its scripts from here (S2838), and
# the two files a guard reads. `main-checkout`, the path of the checkout they serve, is written last and only
# where they pass (`tools_shell_passes`). Where they do not, the last good build's scripts are kept in their place, and with none of
# those either every hook runs the main checkout's copy. TOOLS_SHELL_WHY says what failed; the build itself is kept either way. A commit that holds no dispatcher (a suite's fixture) keeps none, and says nothing.
tools_shell() {
  local clone=$1 sha=$2 to=$3 main= p paths=()
  TOOLS_SHELL_WHY=
  tools_shell_none "$to"
  git -C "$clone" cat-file -e "$sha:scripts/hooks/karo-kept.sh" 2>/dev/null || return 0
  main=$(git -C "$clone" rev-parse --path-format=absolute --git-common-dir 2>/dev/null); main=${main%/.git}
  while IFS= read -r p; do paths+=("$p"); done < <(git -C "$clone" ls-tree --name-only "$sha" -- "${TOOLS_SHELL[@]}" 2>/dev/null)
  if ! git -C "$clone" archive "$sha" -- "${paths[@]}" 9>&- | tar -x -C "$to" 9>&-; then TOOLS_SHELL_WHY="could not be copied"
  elif tools_shell_passes "$to"; then printf '%s\n' "$main" > "$to/main-checkout"; return 0
  fi
  # the last good build's scripts go on, where they pass beside this one's guard: a wait or a watchdog names them by `good/scripts/`
  tools_shell_none "$to"
  p=$TOOLS_SHELL_WHY
  if [ -r "$TOOLS/good/main-checkout" ] && [ ! "$TOOLS/good" -ef "$to" ]; then
    TOOLS_SHELL_WHY=
    ( cd "$TOOLS/good" && for f in scripts Makefile research; do [ ! -e "$f" ] || cp -a "$f" "$to/" || exit 1; done ) \
      && tools_shell_passes "$to" && : > "$to/shell-of" && printf '%s\n' "$main" > "$to/main-checkout" || tools_shell_none "$to"
  fi
  TOOLS_SHELL_WHY=$p
  return 1
}

# tools_shell_linked <clone> <from> <sha> <directory>: true where <sha>'s scripts are <from>'s, passed as they were kept: they are linked into
# <directory>, `main-checkout` last. False too where <from> keeps none, or kept an older build's in their place (`shell-of`)
tools_shell_linked() {
  local at=$TOOLS/good.$2 f
  [ -e "$at/main-checkout" ] && [ ! -e "$at/shell-of" ] && git -C "$1" diff --quiet "$2" "$3" -- "${TOOLS_SHELL[@]}" 2>/dev/null || return 1
  for f in "${TOOLS_SHELL[@]%%/*}"; do [ ! -e "$at/$f" ] || [ -e "$4/$f" ] || cp -al "$at/$f" "$4/" 2>/dev/null || { tools_shell_none "$4"; return 1; }; done
  cp "$at/main-checkout" "$4/main-checkout"
}

# tools_shell_none <directory>: the scripts kept there removed, the file that offers them first
tools_shell_none() { rm -f "${1:?}/main-checkout" "$1/shell-of"; rm -rf "${1:?}/scripts" "${1:?}/Makefile" "${1:?}/research"; }

# tools_shell_passes <directory>: each script there parses, and its dispatcher passes one harmless call of every event the settings
# hook, by the launcher's own exits (80 a pass). A call's world is a scratch one - its home, logs, events and working directory, a main
# checkout with nothing in it, no session named - and starts no watchdog (`KARO_SELF_CHECK`), so nothing live is read or written.
# EVERY GUARD'S STATE THAT DEFAULTS TO /tmp IS NAMED THERE: calls with no session share one file of it, and the batching guard's made the
# sixth check in a row a block (2026-12-24)
tools_shell_passes() {
  # PROCESS: GUESS - 30 seconds for a call that takes under 1, unmeasured at load
  local at=$1 f ev try rc secs=${KARO_TOOLS_SHELL_SECS:-30}
  try=$(mktemp -d) || { TOOLS_SHELL_WHY="could not be tried"; return 1; }
  for f in karo-hook karo-kept.sh; do sh -n "$at/scripts/hooks/$f" 9>&- || TOOLS_SHELL_WHY="has a syntax error in scripts/hooks/$f"; done
  for f in "$at"/scripts/*.sh "$at"/scripts/hooks/*.sh "$at"/scripts/hooks/lib/*.sh "$at"/scripts/container/*.sh "$at"/scripts/gates/*.sh; do
    [ -z "$TOOLS_SHELL_WHY" ] && [ -e "$f" ] || continue
    bash -n "$f" 9>&- || TOOLS_SHELL_WHY="has a syntax error in ${f#"$at"/}"
  done
  mkdir -p "$try/home" "$try/main"
  # the marker the dispatcher reads is the scratch main's until the calls have passed
  printf '%s\n' "$try/main" > "$at/main-checkout"
  for ev in SessionStart UserPromptSubmit PreToolUse PostToolUse PostToolUseFailure SubagentStart SubagentStop Stop; do
    [ -z "$TOOLS_SHELL_WHY" ] || break
    ( cd "$try/main" && printf '{"hook_event_name": "%s", "tool_name": "Bash", "tool_input": {"command": "true"}}' "$ev" \
      | timeout "$secs" env -i PATH="$PATH" HOME="$try/home" TMPDIR="$try" KARO_TOOLS_DIR="$try/tools" CLONE_MAIN="$try/main" \
        GUARD_LOG_DIR="$try/log" KARO_EVENTS_DIR="$try/events" MEASURE_STATE_DIR="$try/state" KARO_SELF_CHECK=1 \
        BATCH_STATE_DIR="$try/state" KARO_ARCHIVE_FIRST_STATE="$try/state" KARO_GUARD_HOOK=1 sh "$at/scripts/hooks/karo-kept.sh" "$ev" ) > "$try/said" 2>&1 9>&-
    rc=$?
    [ "$rc" -eq 80 ] || { TOOLS_SHELL_WHY="failed a $ev call (exit $rc)"; cat "$try/said"; }
  done
  rm -f "$at/main-checkout"
  rm -rf "${try:?}"
  [ -z "$TOOLS_SHELL_WHY" ]
}

# tools_slot: the slot for the build of STORE_MINE, `tool_store_turn`'s <take>, in tools_build's names
# A BUILD SLOT AND A PHASE LINE (feature 461 T207, `build-slot.sh`): the refresh was the largest build no slot bounded once T62
# landed (T207's census); it takes a wide slot, and is booked as `tool-build` named `l7r-tools` - a test's
# fake cargo takes the machine's slots only where it names its own directory
# ON THE RESERVED TOKENS (477 T689, T707): the lane's runner waits on this build under the tools lock (6+ minutes at ~03:31Z
# 2026-12-17, three hand-ins waiting, compiling at a wide slot's -j 3), so develop's joins the token pool as a critical run does
# AND IN THE CRITICAL SLOT (497 T11), or the refresh waits in line with every builder
tools_slot() {
  if [ -z "$BUILD_SLOT_REAL${KARO_BUILD_SLOT_DIR:-}" ]; then BUILD_SLOT_FD= BUILD_SLOT_KIND=none BUILD_SLOT_T0= BUILD_SLOT_UNDER=; return 0; fi
  # a move that touched no source of the three has nothing to compile: no slot (489 T47), told against this directory's own last build
  HOME=$TOOLS_REAL build_slot_tell "$tgt/tool/.refresh-began" "$src" "" "$tgt"/tool/{karo-guard,karo-gate,karo-rust}
  KARO_TOOL_BUILD_SLOT=${BUILD_SLOT_TOLD:-${KARO_TOOL_BUILD_SLOT:-}} HOME=$TOOLS_REAL build_slot_take "l7r-tools (pid $$): cargo build --profile tool of develop's ${sha:0:10}" "" "$clone" l7r-tools tool-build "" critical
}

# tools_cargo_build <word>...: cargo's build of the crates <word>... in its caller's `src` and `tgt`, by its `cargo` and with its `yields`, in the
# gate's build environment (karo-gate.sh's `plain`, 451 T247): no coverage flag or wrapper a caller's cover run set reaches it. What cargo
# compiled, and why (`cargo_log_apart`, S1750), goes to <tgt>/cargo.json, which `tools_phase` reads; the diagnostics are still rendered to
# the log (499 T62), when cargo ends
tools_cargo_build() {
  local rc
  mkdir -p "$tgt"
  ( cd "$src" && env -u RUSTFLAGS -u CARGO_ENCODED_RUSTFLAGS -u CARGO_BUILD_RUSTFLAGS -u RUSTDOCFLAGS -u CARGO_ENCODED_RUSTDOCFLAGS \
    -u RUSTC_WORKSPACE_WRAPPER -u RUSTC_WRAPPER -u LLVM_PROFILE_FILE -u CARGO_LLVM_COV -u CARGO_LLVM_COV_SHOW_ENV \
    -u CARGO_LLVM_COV_TARGET_DIR -u CARGO_LLVM_COV_BUILD_DIR RUSTUP_HOME="${RUSTUP_HOME:-$TOOLS_REAL/.rustup}" \
    CARGO_HOME="${CARGO_HOME:-$TOOLS_REAL/.cargo}" CARGO_TARGET_DIR="$tgt" CARGO_LOG="$CARGO_WHY" "${yields[@]}" \
    "$cargo" build --profile tool --quiet --message-format=json-render-diagnostics --manifest-path "$src/rust/Cargo.toml" "$@" ) > "$tgt/cargo.json" 2> "$tgt/cargo.err" 9>&-
  rc=$?
  cargo_log_apart "$tgt/cargo.err" "$tgt/cargo.json"
  cat "$tgt/cargo.err" >&2; rm -f "$tgt/cargo.err"
  return "$rc"
}

# tools_phase <name>: the build's Phase line, in its caller's `gate`, `clone`, `t0`, `rc`, `owner` and `tgt`, naming what cargo compiled
tools_phase() {
  BUILD_SLOT_CARGO_JSON=$tgt/cargo.json build_slot_phase "$gate" "$clone" "$t0" "$rc" "$1" "${owner[0]:-}" "${owner[1]:-}"
  rm -f "$tgt/cargo.json"
}

# tools_compile: STORE_MINE built in <tgt>, checked and each kept in the store; false, and TOOLS_WHY says why, where one is not
tools_compile() {
  local gate=${KARO_TOOL_PHASE_GATE:-} t0 rc b crates=() owner yields=() watch=
  # out of its line for a slot, a token or another's compile, nothing its own to build: it gave way there (502 T38)
  [ "${#STORE_MINE[@]}" -gt 0 ] || { TOOLS_WHY="gave way"; return 1; }
  TOOLS_GAVE=
  for b in "${STORE_MINE[@]}"; do
    case $b in karo-guard) crates+=(-p karo_guard) ;; karo-gate) crates+=(-p karo_gate) ;; karo-rust) crates+=(-p karo_gate_rustc) ;; esac
  done
  t0=$(_build_slot_s "${EPOCHREALTIME/[.,]/}")
  build_slot_began "$tgt/tool/.refresh-began" "$src"
  if tools_yielding; then
    yields=(RUSTC_WRAPPER="$dir/rustc-yield" KARO_TOOLS_GIVE_WAY="$dir/give-way")
    tools_watch "$BASHPID" < /dev/null > /dev/null 2>&1 & watch=$!
  fi
  tools_cargo_build "${crates[@]}"
  rc=$?
  [ -z "$watch" ] || { kill "$watch" 2>/dev/null; wait "$watch" 2>/dev/null; }
  [ "$rc" -eq 0 ] || [ -z "$watch" ] || { tools_first "$dir/give-way"; TOOLS_GAVE=$TOOLS_LINE; }
  build_slot_ended "$tgt/tool/.refresh-began" "$rc"
  # the stamp speaks for all three: after a build of some, the next is told wide
  [ "${#STORE_MINE[@]}" -eq 3 ] || rm -f "$tgt/tool/.refresh-began"
  build_slot_drop
  gate=$(build_slot_writer "$tgt" "$TOOLS")
  # ONE OWNER (470 T74): the refresh is 464 T62's shared build, filed there - by the mirror clone's fallback (its feature.json) its
  # lines sat in 9 features' logs on 2026-12-02 (358: 95, 464: 252, 471: 109, 474: 34, 475: 28, ...), so a one-feature census missed
  # dc7abca978's and `make task-time F=` booked it to whatever feature started last. `KARO_TOOLS_OWNER` ("<feature> <task>") moves it
  owner=(${KARO_TOOLS_OWNER:-464 T62})
  tools_phase l7r-tools
  if [ -n "$TOOLS_GAVE" ]; then TOOLS_WHY="gave way"
  elif [ "$rc" -ne 0 ]; then TOOLS_WHY="did not build (cargo exit $rc; $TOOLS/build.log)"
  else
    for b in "${STORE_MINE[@]}"; do
      if [ ! -x "$tgt/tool/$b" ]; then TOOLS_WHY="built no $b"
      elif [ "$b" = karo-guard ] && ! "$tgt/tool/$b" --self-check < /dev/null > /dev/null 9>&-; then TOOLS_WHY="failed karo-guard --self-check"
      elif [ "$b" = karo-gate ] && ! "$tgt/tool/$b" --version < /dev/null > /dev/null 9>&-; then TOOLS_WHY="failed karo-gate --version"
      else tool_store_put "$b"; fi
      [ -z "$TOOLS_WHY" ] || break
    done
  fi
  [ -z "$TOOLS_WHY" ] || { tool_store_fail "$TOOLS_WHY"; return 1; }
}

# tools_lay <program> <to>: <program> laid at <to> as a hard link of the good build's where it is the same byte for byte, else of <program>
# itself where that is one kept (the store's, a kept build's; never cargo's own in a target, S2854), else copied.
# Most moves of develop change no tool, and 62 kept builds stood at 18 GB, a copy each (2026-12-24); one inode also tells a runner at
# once that its program did not change (`same_program`, rust/gate/crates/lane_batch/src/built.rs). NOTHING MAY WRITE A KEPT PROGRAM IN
# PLACE, or every build sharing it changes: put a new file there and rename it
# PROCESS: TOOL_BUILD_SHARED_BY_CONTENT.kept_build_linked
tools_lay() {
  local last="$TOOLS/good/${2##*/}"
  { [ -x "$last" ] && cmp -s "$1" "$last" && ln "$last" "$2" 2>/dev/null; } && return 0
  case $1 in "$TOOLS"/store/*|"$TOOLS"/good.*) ln "$1" "$2" 2>/dev/null && return 0 ;; esac
  cp "$1" "$2"
}

# tools_listed <binary's .d> <tree it was built in>: the files of <tree> cargo compiled the binary from, from the tree's root, one a line;
# false where the list is unread, names none or escapes a character
tools_listed() {
  local line listed
  { read -r line < "$1"; } 2>/dev/null && [[ $line != *\\* ]] \
    && listed=$(tr ' ' '\n' <<< "${line#*: }" | xargs -d '\n' realpath -ms | sed -n "s|^$2/||p") && [ -n "$listed" ] && printf '%s\n' "$listed"
}

# tools_build <clone> <sha>: develop's <sha> checked out into `src/`, built in `target/`, checked and kept as `good.<sha>`; TOOLS_WHY says
# why not, empty where it is kept. Run under the lock.
tools_build() {
  local clone=$1 sha=$2 dir=$TOOLS src="$TOOLS/src" tgt="$TOOLS/target" cargo b at from new="$TOOLS/new.develop"
  TOOLS_WHY= TOOLS_GAVE=
  tools_cargo; cargo=$TOOLS_CARGO
  echo "l7r-tools: building develop's ${sha:0:10} from $clone ($(date -u +%FT%TZ)) with cargo $cargo"
  mkdir -p "$src"
  tools_target "$tgt" || { TOOLS_WHY="could not be given a folder to build in"; return 1; }
  if ! GIT_INDEX_FILE="$dir/src.index" git -C "$clone" --work-tree="$src" read-tree --reset -u "$sha"; then
    TOOLS_WHY="could not be checked out"
  elif ! declare -F build_slot_take tool_store_turn > /dev/null \
    && { ! . "${BASH_SOURCE[0]%/*}/build-slot.sh" || ! . "${BASH_SOURCE[0]%/*}/tool-store.sh"; }; then
    TOOLS_WHY="could not be built: a library beside ${BASH_SOURCE[0]} is missing"  # never the loop below with its turn undefined
  else
    build_slot_cargo "$cargo"
    # EACH OF THE THREE ASKED OF THE STORE FIRST (497 T90, `tool-store.sh`): the ones some tree built from the same code are copied, one
    # compiling elsewhere is waited for, and cargo builds what is left
    STORE_PLAIN=1  # PROCESS: NONE - `tools_compile` clears the compiler flags itself
    STORE_LEAVE=tools_gives_way
    tool_store_open "$src" "$tgt/tool" karo-guard karo-gate karo-rust
    until tool_store_turn tools_slot; do
      tools_compile && continue
      [ -z "$TOOLS_GAVE" ] && tools_target_lost "$tgt" || break
      TOOLS_WHY=; tool_store_open "$src" "$tgt/tool" karo-guard karo-gate karo-rust
    done
  fi
  # from the store, or the target this call built in; checked where they are to be kept
  [ -n "$TOOLS_WHY" ] || { rm -rf "$new" && mkdir -p "$new"; } || TOOLS_WHY="could not be kept"
  for b in karo-guard karo-gate karo-rust; do
    [ -z "$TOOLS_WHY" ] || break
    at=$tgt/tool/$b from=$src
    if [ -n "$STORE_ON" ] && tool_store_kept "$b"; then
      at=$STORE_AT/$b; tools_first "$STORE_AT/tree"; from=$TOOLS_LINE
      [ -n "${STORE_DONE[$b]:-}" ] || { touch "$STORE_AT"; tool_store_log "$b" "${STORE_WAITED:-served}"; }
    fi
    tools_lay "$at" "$new/$b" || TOOLS_WHY="could not be kept"
    # `compiled`, the three programs' sources as `tools_quiet` reads them: none kept where one program's list cannot be read
    [ -n "$TOOLS_WHY" ] || tools_listed "$at.d" "$from" > "$new/$b.listed" || rm -f "$new/$b.listed"
  done
  [ -n "$TOOLS_WHY" ] || tools_passes "$new"
  [ -n "$TOOLS_WHY" ] || ! cat "$new"/{karo-guard,karo-gate,karo-rust}.listed > "$new/compiled.all" 2>/dev/null \
    || LC_ALL=C sort -u "$new/compiled.all" > "$new/compiled" || rm -f "$new/compiled"
  rm -f "$new"/*.listed "$new/compiled.all"
  [ -z "$TOOLS_WHY" ] || rm -rf "$new"
  [ -z "$TOOLS_WHY" ] || return 1
  tools_shell "$clone" "$sha" "$new"
  # made beside and renamed whole, so no call meets a part of one
  { printf '{"commit": "%s", "dirty": {}}' "$sha" > "$new/karo-gate.build.json" \
    && printf '{"commit": "%s", "dirty": {}}' "$sha" > "$new/karo-rust.build.json" \
    && printf '%s\n' "$sha" > "$new/commit" && printf '%s\n' "$clone" > "$new/clone"; } || { TOOLS_WHY="could not be kept"; return 1; }
  tools_kept "$sha" || rm -rf "$TOOLS/good.$sha"
  mv -T "$new" "$TOOLS/good.$sha" 2>/dev/null || { rm -rf "$new"; tools_kept "$sha"; } || { TOOLS_WHY="could not be kept"; return 1; }
}

# tools_adopt <clone> <from> <sha>: true where <sha>'s tool sources are <from>'s, or differ in no program (`tools_quiet`: comments, and
# files <from>'s programs were not compiled from). <from>'s kept build is then kept as <sha>'s too, its programs linked (`tools_lay`), so a
# tree at <sha> finds one that holds its sources exactly (`tools_may`); its `compiled` list with it, since no line that brings a file in
# moved. Scripts that did not move are linked too, so such a commit costs the names alone. SOURCES THAT DID NOT MOVE AT ALL ARE TAKEN SO
# SINCE S2854: left to the build until then, 152 of 199 moves of develop to 2026-12-29T15:47Z each cost a checkout, a slot and a run of cargo
# PROCESS: TOOL_BUILD_SHARED_BY_CONTENT.rebuilt_on_program_change
tools_adopt() {
  local clone=$1 from=$2 sha=$3 new="$TOOLS/new.adopt.$BASHPID" b
  tools_kept "$from" \
    && tools_quiet "$clone" "$TOOLS/good.$from/compiled" "$from" "$sha" "${TOOLS_SOURCES[@]}" || return 1
  rm -rf "$new" && mkdir -p "$new" || return 1
  for b in karo-guard karo-gate karo-rust; do tools_lay "$TOOLS/good.$from/$b" "$new/$b" || return 1; done
  for b in karo-gate karo-rust; do printf '{"commit": "%s", "dirty": {}}' "$sha" > "$new/$b.build.json" || return 1; done
  [ ! -e "$TOOLS/good.$from/compiled" ] || cp "$TOOLS/good.$from/compiled" "$new/compiled" || return 1
  tools_shell_linked "$clone" "$from" "$sha" "$new" || tools_shell "$clone" "$sha" "$new"
  printf '%s\n' "$sha" > "$new/commit" && printf '%s\n' "$clone" > "$new/clone" && rm -rf "$TOOLS/good.$sha" && mv -T "$new" "$TOOLS/good.$sha"
}

# tools_refresh <clone> <sha>: develop's <sha> built and checked (`tools_build`), or its build taken where one is kept already, and made
# the good build - or stamped failed, the good build left as it was, with one line saying so. Run under the lock by
# tools_check. 75 where it gave way (502 T38, the header): no build of <sha>, no stamp of a failed one.
tools_refresh() {
  local clone=$1 sha=$2 good= TOOLS_SHELL_WHY=
  tools_first "$TOOLS/good/commit"; good=$TOOLS_LINE
  [ "$good" = "$sha" ] && { printf '%s\n' "$clone" > "$TOOLS/good/clone"; return 0; }
  tools_first "$TOOLS/failed"; [ "$TOOLS_LINE" = "$sha" ] && return 0
  if tools_kept "$sha"; then
    touch "$TOOLS/good.$sha"; printf '%s\n' "$clone" > "$TOOLS/good.$sha/clone"
    # one kept before the hooks' scripts were (or by a refresh of then) is given them
    [ -e "$TOOLS/good.$sha/main-checkout" ] || tools_shell "$clone" "$sha" "$TOOLS/good.$sha"
  elif [ -n "$good" ] && tools_adopt "$clone" "$good" "$sha"; then
    echo "l7r-tools: develop's ${sha:0:10} changes no line a tool is built from, comments apart: ${good:0:10}'s build is its own (526 T12)"
  elif ! tools_build "$clone" "$sha"; then
    if [ -n "$TOOLS_GAVE" ]; then
      echo "l7r-tools: develop's ${sha:0:10} gave way at $(date -u +%FT%TZ) to $(if [ "$TOOLS_GAVE" = lane ]; then echo "a lane step that waits for the tools"; else echo "${TOOLS_GAVE:0:10}, develop's tip since"; fi); its finished crates stay (502 T38)"
      return 75
    fi
    printf '%s\n' "$sha" > "$TOOLS/failed"
    local stay="no copy at all: a call in any tree but a builder's is refused"; [ -n "$good" ] && stay="develop's ${good:0:10}"
    printf "l7r-tools: develop's %s %s, so it is kept off: the tools stay on %s (feature 464 T62)\n" "${sha:0:10}" "$TOOLS_WHY" "$stay" | tee "$TOOLS/notice"
    return 1
  fi
  # the link swapped in one rename: a call never finds no good build mid-move; the build before is kept (a runner may still run it)
  ln -sfn "good.$sha" "$TOOLS/good.link" && mv -T "$TOOLS/good.link" "$TOOLS/good" || return 1
  tools_prune "$clone" "$sha" "$good"
  tools_replaced "$TOOLS/target"
  rm -f "$TOOLS/failed" "$TOOLS/notice"
  [ -z "$TOOLS_SHELL_WHY" ] || printf "l7r-tools: develop's %s: its hooks' shell %s, so every hook runs %s until develop's next build (%s)\n" \
    "${sha:0:10}" "$TOOLS_SHELL_WHY" "$([ -e "$TOOLS/good/main-checkout" ] && echo "develop's last good one" || echo "the main checkout's")" "$TOOLS/build.log" | tee "$TOOLS/notice"
  echo "l7r-tools: develop's ${sha:0:10} is the tools' build"
}

# tools_prune <clone> <sha>...: the kept builds past KARO_TOOLS_KEEP removed, never <sha>'s (the one just made, the good one)
tools_prune() {
  local clone=$1
  shift
  # THE KEPT BUILDS (461 T213): the newest KARO_TOOLS_KEEP (a GUESS knob, 8; never under the two above) stay, so a pool tree whose base
  # is a few tool changes behind develop still matches one (`tools_same`) - 156 of develop's 346 commits in the day to 2026-11-29 23:20Z
  # moved a tool source, so with two kept a tree fell to its own build at its second; each is 56 MB
  # A BUILD A LIVE TREE NAMES IS KEPT besides them (461 T217): the refresh built 13 develop tips in 72 minutes on 2026-11-29/30 (one
  # per ~5.4 min), so the eight lasted about 43 and a tree's stamp outlived its build (the land tree's named 1d58993e0c, evicted by
  # 00:53Z; its next call a full own build; docs/process/TOOL_BUILD_SHARED_BY_CONTENT/measurements/2026-11-30/461-t214-tools-share/). Chosen over a bigger knob, which
  # only moves the horizon: a build any worktree of the clone stands at (HEAD) or whose `.tools-same.*` stamp (under
  # `KARO_TOOLS_TARGETS`, a test seam, else <home>/.cache/l7r-cargo-target, /<the tree's name>/tool/) names is not counted or
  # removed; a removed tree pins nothing. Bounded by the trees: at most three builds a tree, in practice one or two in all. So is a
  # build some process runs: a runner stays on the program it started as while develop's moves leave it the same, for more moves than
  # are kept, and starts others by its own path.
  local keep=${KARO_TOOLS_KEEP:-8} n=0 pins=" $* " w h f d targets=${KARO_TOOLS_TARGETS:-$HOME/.cache/l7r-cargo-target}
  [ "$keep" -ge 2 ] 2>/dev/null || keep=2
  # the running build and the one before it (tool-running.sh), however old
  # PROCESS: HOOK_AND_GUARD_BRANCH.running_build_named
  for f in running running.before; do tools_first "$TOOLS/$f/commit"; pins="$pins $TOOLS_LINE"; done
  while read -r w h; do
    case $w in
      worktree) f=$h ;;
      HEAD) [ -d "$f" ] || continue; pins="$pins $h"
        for f in "$targets/${f##*/}"/tool/.tools-same.*; do [ -r "$f" ] && { tools_first "$f"; pins="$pins $TOOLS_LINE"; }; done ;;
    esac
  done < <(git -C "$clone" worktree list --porcelain 2>/dev/null)
  while IFS= read -r d; do
    d=${d#*/good.}; pins="$pins ${d%%/*}"
  # by `find`: the image's `readlink` ends at the first link it may not read, and names none after it
  done < <(find /proc -maxdepth 2 -path '/proc/[0-9]*/exe' -printf '%l\n' 2>/dev/null | grep -F "/good." | sort -u)
  while IFS= read -r d; do
    d=${d%/}
    case " $pins " in *" ${d##*/good.} "*) continue ;; esac
    n=$((n + 1)); [ "$n" -le $((keep - 2)) ] || rm -rf "$d"
  done < <(ls -1dt "$TOOLS"/good.*/ 2>/dev/null)
  return 0
}

# tools_replaced <target>: what later builds replaced in <target> removed (`sweep/replaced.rs`), by the good build's guard, under the lock
# its caller holds; the disk's hourly sweep reads no directory of the tools. Its one line goes to the log; a guard of before S1826 answers
# with its usage, and neither that nor a failure is the refresh's
# PROCESS: DISK_SWEPT_BY_AGE.tools_replaced
# A target may be a link to another disk (2026-12-27): it is handed over resolved, since the sweep removes nothing under a link and says nothing.
tools_replaced() {
  "$TOOLS/good/karo-guard" --scratch-sweep replaced "$(readlink -f "$1")" < /dev/null 2> /dev/null || true
}

# THE SEARCH PROGRAM AND THE BROWSER PROGRAM ARE BUILT ONCE TOO (the GM, 2026-12-24: tools are compiled in one place, for develop):
# `l7r-embed` and `l7r-browser` were compiled in whichever tree ran them. They stand apart from the three above because no hook asks
# for them: each is built after the tools every hook needs, in a checkout, a target and a lock of its own and a common build slot, so
# neither holds the refresh up; and only where its own sources moved, which the two did in 6 commits of develop in the ten days before.
# UNDER `side/`: `<name>` a link to `<name>.<sha>/` (the program, its `.build.json`, `commit`, `clone`, and `key`, the store's of its
# content), `src/` the checkout of what a build reads, `target/`, `lock`, `failed.<name>` and `build.log`. The drawing programs (building-maps,
# hamlet) are not here: each tree builds its own.
# PROCESS: HOOK_AND_GUARD_BRANCH.guard_from_develop

# A PROJECT'S OWN PROGRAMS ARE KEPT HERE TOO (F532.T24): those its lists, `.settings/project/`, start by `karo-gate.sh project <folder>`. A hook
# asks for one through the gate, and with none kept says so and skips its query, as with any tool not built (exit 75).

# ANOTHER PROJECT'S PROGRAMS ARE KEPT IN A PLACE OF ITS OWN (S2833), `projects/<its path, a + for each />/`, laid out as `side/` is. They are built from
# that project's own `develop`, and on the crates that its manifests name in the running build's `source/` (tool-running.sh), so a move of the
# running build owes them as a move of its `develop` does. With no build named as running there is nothing to build them on. Such a project
# is known by its main checkout, not its coordinator's tree.
# PROCESS: HOOK_AND_GUARD_BRANCH.running_build_named

# tools_project <clone>: true for a project whose tools are another repository's: `on` names that one, and <clone> has no launcher of its own
tools_project() {
  tools_first "$TOOLS/on"
  [ -n "$TOOLS_LINE" ] && [ "$TOOLS_LINE" != "$1" ] && [ ! -e "$1/scripts/gates/karo-gate.sh" ]
}

# tools_project_of <tree>: TOOLS_CLONE, the main checkout of the project <tree> is of, links followed; empty where it is in no repository
# (`karo_os::listed` finds the project's place by the same path)
tools_project_of() {
  tools_common_of "$1"
  TOOLS_CLONE=${TOOLS_COMMON:+$(cd -P "${TOOLS_COMMON%/.git}" 2>/dev/null && pwd)}
}

# tools_side_of <clone>: SIDE_AT, the place of <clone>'s programs; SIDE_OTHER, set for another project, and SIDE_BASE, the commit of the
# running build that its programs are built on, empty with none; SIDE_SAYS, whose commit a line names
tools_side_of() {
  SIDE_AT=$TOOLS/side SIDE_OTHER= SIDE_BASE= SIDE_SAYS="develop's"
  tools_project "$1" || return 0
  SIDE_OTHER=1 SIDE_SAYS="$1's"
  SIDE_AT=${1#/}; SIDE_AT=$TOOLS/projects/${SIDE_AT//\//+}
  tools_side_base; SIDE_BASE=$TOOLS_LINE
}

# tools_side_base: TOOLS_LINE, the commit of the running build where its source is kept beside it
tools_side_base() { TOOLS_LINE=; [ ! -d "$TOOLS/running/source/rust" ] || tools_first "$TOOLS/running/commit"; }

# tools_side_on_base <file>: true where <file> names the running build as it stands; true for the tools' own programs, built on none
tools_side_on_base() {
  local was=
  [ -n "$SIDE_OTHER" ] || return 0
  [ -r "$1" ] && read -r was < "$1"
  [ "$was" = "$SIDE_BASE" ]
}

# tools_side_names <clone> <sha>: SIDE_NAMES, the programs kept here: the two, and what the project's lists at <sha> name, `rust/<a>/<b>` as
# `karo-<a>-<b>`
tools_side_names() {
  local f
  SIDE_NAMES=(l7r-embed l7r-browser)
  while read -r _ f; do f=${f#rust/}; SIDE_NAMES+=("karo-${f//[\/_]/-}"); done < <(git -C "$1" grep -hoE 'project rust/[a-z]+/[a-z_]+' "$2" -- .settings/project 2>/dev/null | sort -u)
}

# tools_side_paths <name>: SIDE_PATHS, the sources of a program kept here, and SIDE_READS, where all that it is built from stands: a
# project's own is built on the gate's crates, and an edit of those is no work of a builder's on the program; false for any other program
tools_side_paths() {
  local rest=${1#karo-}
  SIDE_READS=()
  case $1 in
    karo-gate*|l7r-building-maps) return 1 ;;
    karo-*-*) SIDE_PATHS=("rust/${rest%%-*}/$(rest=${rest#*-}; echo "${rest//-/_}")"); SIDE_READS=(rust/gate rust/guard "rust/${rest%%-*}") ;;
    l7r-embed) SIDE_PATHS=(rust/embed scripts/container/onnxruntime.pin) ;;
    l7r-browser) SIDE_PATHS=(rust/browser scripts/container/chromium.pin) ;;
    *) return 1 ;;
  esac
}

# tools_side_owed <clone> <name> <sha>: true where develop's <sha> holds other sources of <name> than its kept build's, comments apart, and
# no build of those failed within the hour. The workspace's files count here; the store's key then says whether what <name> reads of them moved
tools_side_owed() {
  local clone=$1 name=$2 sha=$3 at was
  tools_side_of "$clone"; at=$SIDE_AT/$name
  [ -z "$SIDE_OTHER" ] || [ -n "$SIDE_BASE" ] || return 1
  tools_side_paths "$name" && git -C "$clone" cat-file -e "$sha:${SIDE_PATHS[0]}/Cargo.toml" 2>/dev/null || return 1
  local paths=("${SIDE_PATHS[@]}" "${SIDE_READS[@]}" rust/Cargo.toml rust/Cargo.lock .cargo/config.toml ':(exclude)*.md')
  # which of a project's crates its program is built on is not known here: the store's key then says whether what it reads moved
  [ -z "$SIDE_OTHER" ] || paths+=(rust)
  tools_first "$at/clone"; was=$TOOLS_LINE; tools_first "$at/commit"
  [ "$was" = "$clone" ] && [ -x "$at/$name" ] && tools_side_on_base "$at/base" \
    && { [ "$TOOLS_LINE" = "$sha" ] || git -C "$clone" "${TOOLS_QUIET[@]}" "$TOOLS_LINE" "$sha" -- "${paths[@]}" 2>/dev/null; } && return 1
  tools_first "$SIDE_AT/failed.$name"
  # PROCESS: GUESS - an hour: a build stopped by the machine is tried again, one that cannot pass costs a try an hour
  [ -z "$TOOLS_LINE" ] || [ -z "$(find "$SIDE_AT/failed.$name" -mmin -60 2>/dev/null)" ] || ! tools_side_on_base "$SIDE_AT/failed-base.$name" \
    || ! git -C "$clone" "${TOOLS_QUIET[@]}" "$TOOLS_LINE" "$sha" -- "${paths[@]}" 2>/dev/null
}

# tools_side_any <clone>: true where one of them is owed at develop's tip, TOOLS_WANT (`tools_develop` first)
tools_side_any() {
  local b
  [ -n "$TOOLS_WANT" ] || return 1
  tools_side_names "$1" "$TOOLS_WANT"
  for b in "${SIDE_NAMES[@]}"; do ! tools_side_owed "$1" "$b" "$TOOLS_WANT" || return 0; done
  return 1
}

# tools_side_lib <clone>: TOOLS_LIB (`tools_lib`), but this copy where that one, an older develop's, knows no `side`
tools_side_lib() {
  # another project has no copy of its own: this one, the running build's
  if [ -n "$SIDE_OTHER" ]; then TOOLS_LIB=$(cd "${BASH_SOURCE[0]%/*}" && pwd)/tool-source.sh; return 0; fi
  tools_lib "$1"
  grep -q '^tools_side_build()' "${TOOLS_LIB%/*}/tool-refresh.sh" 2>/dev/null || TOOLS_LIB=$(cd "${BASH_SOURCE[0]%/*}" && pwd)/tool-source.sh
}

# tools_side_start <clone>: the build of what is owed of the two started detached, where none runs. Called at the end of develop's refresh and by a
# call of either. EVERY DESCRIPTOR BUT ITS STDIO IS CLOSED: the refresh's own lock is among them, and would be held to this build's end
tools_side_start() {
  local f
  [ -z "${KARO_TOOLS_NO_SIDE:-}" ] || return 0  # a suite's, that counts another build's calls of cargo
  tools_develop "$1"
  tools_side_any "$1" && mkdir -p "$SIDE_AT" || return 0
  [ -z "$SIDE_OTHER" ] || printf '%s\n' "$1" > "$SIDE_AT/clone"
  tools_side_lib "$1"
  ( for f in /proc/"$BASHPID"/fd/*; do f=${f##*/}; case $f in 0|1|2|255) ;; *) eval "exec $f>&-" ;; esac; done
    KARO_TOOLS_DIR="$TOOLS" tools_detached setsid nice -n 10 flock -n "$SIDE_AT/lock" bash "$TOOLS_LIB" side "$1" ) < /dev/null >> "$SIDE_AT/build.log" 2>&1 &
}

# tools_side_wait <clone> <name> [<sha>]: for a call that finds no kept <name>, or with <sha> one that lacks its command: one build of what
# is owed, started or stood behind, and waited for until <name> is kept (at <sha>, where given; the other's may go on) or it ends, whatever
# ended it
tools_side_wait() {
  local pid
  tools_side_of "$1"
  mkdir -p "$SIDE_AT" || return 0
  tools_side_lib "$1"
  # PROCESS: GUESS - half an hour at most, as `tools_wait`; a look every half second
  KARO_TOOLS_DIR="$TOOLS" tools_detached setsid -w flock -w "${KARO_TOOLS_WAIT_SECS:-1800}" "$SIDE_AT/lock" bash "$TOOLS_LIB" side "$1" < /dev/null >> "$SIDE_AT/build.log" 2>&1 &
  pid=$!
  while tools_use "$1" "$2"; { [ -z "$TOOLS_BIN" ] || { [ -n "${3:-}" ] && tools_side_owed "$1" "$2" "$3"; }; } && kill -0 "$pid" 2>/dev/null; do sleep 0.5; done
}

# tools_side_slot: the slot for <b>'s build, `tool_store_turn`'s <take>, in tools_side_build's names: a common one, never the critical one or
# the reserved tokens, which are the refresh's
tools_side_slot() {
  if [ -z "$BUILD_SLOT_REAL${KARO_BUILD_SLOT_DIR:-}" ]; then BUILD_SLOT_FD= BUILD_SLOT_KIND=none BUILD_SLOT_T0= BUILD_SLOT_UNDER=; return 0; fi
  HOME=$TOOLS_REAL build_slot_tell "$tgt/tool/$b.began" "$src" "" "$tgt/tool/$b"
  KARO_TOOL_BUILD_SLOT=${BUILD_SLOT_TOLD:-${KARO_TOOL_BUILD_SLOT:-}} HOME=$TOOLS_REAL build_slot_take "l7r-tools (pid $$): cargo build --profile tool of $SIDE_SAYS ${sha:0:10}, $b" "" "$clone" "$b" tool-build
}

# tools_side_compile: <b> built in <tgt> and kept in the store; false, and TOOLS_WHY says why, where it is not
tools_side_compile() {
  local gate=${KARO_TOOL_PHASE_GATE:-} t0 rc yields=() owner
  t0=$(_build_slot_s "${EPOCHREALTIME/[.,]/}")
  build_slot_began "$tgt/tool/$b.began" "$src"
  tools_cargo_build -p "${b//-/_}" --bin "$b"; rc=$?
  build_slot_ended "$tgt/tool/$b.began" "$rc"
  build_slot_drop
  gate=$(build_slot_writer "$tgt" "$TOOLS")
  owner=(${KARO_TOOLS_OWNER:-464 T62})  # the refresh's own (470 T74)
  tools_phase "$b"
  if [ "$rc" -ne 0 ]; then TOOLS_WHY="did not build (cargo exit $rc; $SIDE_AT/build.log)"
  elif ! tools_side_passes "$tgt/tool/$b"; then TOOLS_WHY="does not start"
  elif [ -n "$SIDE_OTHER" ] && { tools_side_base; [ "$TOOLS_LINE" != "$SIDE_BASE" ]; }; then TOOLS_WHY=$SIDE_MOVED
  else tool_store_put "$b"; return 0; fi
  tool_store_fail "$TOOLS_WHY"; return 1
}

# tools_side_lay <program> <to>: linked where <program> is a kept one, the store's or a side build's, else copied
tools_side_lay() { case $1 in "$tgt"/*) cp "$1" "$2" ;; *) ln "$(readlink -f "$1")" "$2" 2>/dev/null || cp "$1" "$2" ;; esac; }

# tools_side_passes <program>: asked nothing it answers with its usage, so it is linked and runs here
tools_side_passes() { "$1" < /dev/null 2>&1 | grep -q "^usage: ${1##*/}"; }

# tools_side_build <clone> <sha>: each of the two that is owed built from develop's <sha> and kept; one that fails leaves its last kept one and
# the other as they are. Run under `side/lock`
tools_side_build() {
  local clone=$1 sha=$2 dir b tree from key new cargo src tgt SIDE_MOVED="was cut off: the running build moved as it compiled"
  tools_side_of "$clone"; dir=$SIDE_AT src=$SIDE_AT/src tgt=$SIDE_AT/target
  tools_cargo; cargo=$TOOLS_CARGO; build_slot_cargo "$cargo"
  # the checkout is of what a build reads alone: a tree of those paths, laid by a private index, so a file that did not move keeps its time
  tools_target "$tgt" || { echo "l7r-tools: $tgt could not be made"; return 1; }
  mkdir -p "$src" "$tgt/tool"; rm -f "$dir/tree.index"
  # cargo asks a file's time alone, and this running build's may be older than what was compiled on another's: its crates are taken anew
  if ! tools_side_on_base "$tgt/base"; then
    while IFS= read -r b; do rm -rf "$tgt/tool/.fingerprint/${b:?}"-*; done \
      < <(grep -rhoP --include=Cargo.toml '^name = "\K[^"]+' "$TOOLS/running/source/rust/" | sort -u)
    printf '%s\n' "$SIDE_BASE" > "$tgt/base"
  fi
  if ! tree=$(export GIT_INDEX_FILE="$dir/tree.index"; set -o pipefail
      git -C "$clone" ls-tree -r "$sha" -- rust .cargo scripts/container | git -C "$clone" update-index --add --index-info && git -C "$clone" write-tree) \
    || ! GIT_INDEX_FILE="$dir/src.index" git -C "$clone" --work-tree="$src" read-tree --reset -u "$tree"; then
    echo "l7r-tools: $SIDE_SAYS ${sha:0:10} could not be checked out into $src"; return 1
  fi
  tools_side_names "$clone" "$sha"
  for b in "${SIDE_NAMES[@]}"; do
    tools_side_owed "$clone" "$b" "$sha" || continue
    echo "l7r-tools: $b of $SIDE_SAYS ${sha:0:10} ($(date -u +%FT%TZ))"
    TOOLS_WHY= STORE_PLAIN=1  # PROCESS: NONE - `tools_cargo_build` clears the compiler flags itself
    tool_store_open "$src" "$tgt/tool" "$b"; key=${STORE_KEYS[$b]:-}
    tools_first "$dir/$b/key"
    if [ -n "$key" ] && [ "$TOOLS_LINE" = "$key" ] && [ -x "$dir/$b/$b" ]; then from=$dir/$b/$b  # what moved is nothing it reads
    else
      until tool_store_turn tools_side_slot; do
        tools_side_compile && continue
        tools_target_lost "$tgt" || break
        TOOLS_WHY=; mkdir -p "$tgt/tool"; printf '%s\n' "$SIDE_BASE" > "$tgt/base"; tool_store_open "$src" "$tgt/tool" "$b"
      done
      from=$tgt/tool/$b
      if [ -z "$TOOLS_WHY" ] && [ -n "$STORE_ON" ] && tool_store_kept "$b"; then
        from=$STORE_AT/$b
        [ -n "${STORE_DONE[$b]:-}" ] || { touch "$STORE_AT"; tool_store_log "$b" "${STORE_WAITED:-served}"; }
      fi
    fi
    new=$dir/new.$b
    [ -n "$TOOLS_WHY" ] || { rm -rf "$new" "$dir/$b.$sha.old" && mkdir "$new" && tools_side_lay "$from" "$new/$b" \
      && printf '{"commit": "%s", "dirty": {}}' "$sha" > "$new/$b.build.json" && printf '%s\n' "$sha" > "$new/commit" \
      && printf '%s\n' "$clone" > "$new/clone" && printf '%s\n' "$key" > "$new/key" \
      && { [ -z "$SIDE_OTHER" ] || printf '%s\n' "$SIDE_BASE" > "$new/base"; } \
      && { [ ! -e "$dir/$b.$sha" ] || mv -T "$dir/$b.$sha" "$dir/$b.$sha.old"; } && mv -T "$new" "$dir/$b.$sha" \
      && ln -sfn "$b.$sha" "$dir/link.$b" && mv -T "$dir/link.$b" "$dir/$b"; } || TOOLS_WHY="could not be kept"
    [ "$TOOLS_WHY" != "$SIDE_MOVED" ] || { echo "l7r-tools: $b $TOOLS_WHY"; return 0; }  # the caller asks again what is owed
    if [ -n "$TOOLS_WHY" ]; then
      printf '%s\n' "$sha" > "$dir/failed.$b"
      [ -z "$SIDE_OTHER" ] || printf '%s\n' "$SIDE_BASE" > "$dir/failed-base.$b"
      printf "l7r-tools: %s of %s %s %s: %s\n" "$b" "$SIDE_SAYS" "${sha:0:10}" "$TOOLS_WHY" \
        "$([ -x "$dir/$b/$b" ] && echo "the last kept one goes on" || echo "none is kept, so a call of it is refused")" | tee "$TOOLS/notice"
      continue
    fi
    rm -f "$dir/failed.$b" "$dir/failed-base.$b"
    # the one before it stays: a search server started from it may start itself again by its own path
    ls -1dt "$dir/$b".*/ 2>/dev/null | tail -n +3 | grep -vxF -e "$dir/$(readlink "$dir/running.$b" 2>/dev/null)/" -e "$dir/$(readlink "$dir/before.$b" 2>/dev/null)/" | xargs -r -d '\n' rm -rf
    echo "l7r-tools: $SIDE_SAYS ${sha:0:10} is $b's build"
  done
  tools_replaced "$tgt"
}
