# scripts/hooks/lib/tool-refresh.sh - THE REFRESH OF THE SHARED TOOLS, `tool-source.sh`'s second half, sourced by it alone (split from it by 502
# T38 at the 1,000-line bar): the wait for a refresh, when one gives way, the build of develop's or staging's tip, and which builds are kept.
# `tool-source.sh`'s header holds the layout under TOOLS and what is built when; its functions and run-as-script ends call these, and
# these call its readers (`tools_develop`, `tools_first`) and use their caller's names (`clone`, `sha`, `dir`, `critical`) where they say so.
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
# STAGING'S BUILD GIVES WAY TO NEITHER, marked or not, but to staging itself (516 T54, `tools_passed`): where staging has left its tip for
# other tool sources, no tree waits for the tip's build (501 T73, `tools_sought`) and no builder's tree stands there (`tools_stood`), it ends at
# its next crate and its compiler tokens are free, once in a row as develop's. A marked run waits behind no older one by `tools_leave` (502 T67).

# tools_wait <clone> <lib>: the refresh of develop's tip run in the foreground under the lock, waited for up to L7R_TOOLS_WAIT_SECS. A
# RUNNER'S QUERY (`L7R_GATE_TOOLS`) takes the lock over (502 T38, the header): it holds `lane-wait` from here to its end, its commit and
# niceness written there, and its own refresh gives way to no other. The lock is asked a second at a time, for develop's tip as it then
# stands; a refresh that gave way exits 75, as `flock -E 75` does where the lock is held.
tools_wait() {
  # PROCESS: GUESS - half an hour at most, the bound the wait had before 502 T38, unmeasured
  local clone=$1 lib=$2 end=$((SECONDS + ${L7R_TOOLS_WAIT_SECS:-1800})) wfd= mine= at lane=()
  [ -n "${L7R_GATE_TOOLS:-}" ] && lane=(L7R_TOOLS_LANE=1)
  while at=$SECONDS; [ "$at" -lt "$end" ]; do
    if [ -n "${lane[*]}" ]; then
      [ -n "$wfd" ] || { exec {wfd}<> "$TOOLS/lane-wait"; } 2>/dev/null || wfd=
      # (another runner's query may hold it: that one's stands for both, and it is asked for again each second)
      [ -z "$wfd" ] || [ -n "$mine" ] || { flock -n "$wfd" && mine=1; }
      [ -z "$mine" ] || printf '%s %s\n' "$TOOLS_WANT" "$(nice)" > "$TOOLS/lane-wait"
    fi
    (
      [ -z "$wfd" ] || exec {wfd}>&-
      exec env "${lane[@]}" L7R_TOOLS_DIR="$TOOLS" flock -E 75 -w 1 "$TOOLS/lock" bash "$lib" refresh "$clone" "$TOOLS_WANT"
    ) >> "$TOOLS/build.log" 2>&1
    [ $? -eq 75 ] || break
    [ "$SECONDS" -gt "$at" ] || sleep 1  # one that gave way at once is not asked again at once
    tools_develop "$clone"; [ -n "$TOOLS_WANT" ] || break
  done
  [ -z "$mine" ] || : > "$TOOLS/lane-wait"
  [ -z "$wfd" ] || exec {wfd}>&-
  return 0
}

# tools_alike <sha> <other>: true where the two commits hold the same tool sources, the last answer kept (a wait asks it each look)
tools_alike() {
  [ "$1" != "$2" ] || return 0
  if [ "${TOOLS_ALIKE_OF:-}" != "$1 $2" ]; then
    git -C "$clone" "${TOOLS_QUIET[@]}" "$1" "$2" -- "${TOOLS_SOURCES[@]}" 2>/dev/null; TOOLS_ALIKE=$? TOOLS_ALIKE_OF="$1 $2"
  fi
  [ "$TOOLS_ALIKE" -eq 0 ]
}

# tools_lane_waits <sha>: true where a runner's query waits for the tools and this refresh of <sha>, not its own, stands in its way: the
# query wants another program, or this one is built at a worse niceness than the query's
tools_lane_waits() {
  local want= at=
  [ -z "${L7R_TOOLS_LANE:-}" ] && [ -s "$TOOLS/lane-wait" ] || return 1
  flock -n -s -E 75 "$TOOLS/lane-wait" true 2>/dev/null; [ $? -eq 75 ] || return 1
  read -r want at < "$TOOLS/lane-wait"
  [ -n "$at" ] || return 1  # not yet said
  : "${TOOLS_NICE:=$(nice)}"
  ! tools_alike "$1" "$want" || [ "$TOOLS_NICE" -gt "$at" ]
}

# tools_passed: in tools_build's names, true where staging's build is of a tip staging has left and nobody needs (516 T54, the header),
# TOOLS_GAVE the tip that took its place
tools_passed() {
  [ -z "${TOOLS_TO_END:-}" ] || return 1
  tools_ref "$clone" staging
  [ -n "$TOOLS_REF" ] && ! tools_alike "$sha" "$TOOLS_REF" && ! tools_sought "$sha" && ! tools_stood "$clone" "$sha" || return 1
  TOOLS_GAVE=$TOOLS_REF
}

# tools_gives_way: in tools_build's names, true where the refresh is to end at its next crate (the header), TOOLS_GAVE saying to what:
# `lane`, or the sha of the tip that took its commit's place
tools_gives_way() {
  TOOLS_GAVE=
  if [ "$branch" = staging ]; then tools_passed; return; fi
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
    read -r -t "${L7R_TOOLS_LOOK_SECS:-1}" -u "$pause"
  done
}

# tools_yielding: `rustc-yield` in <dir>, the refresh's own copy (a pool tree's file may go as its tree is handed out). It refuses CARGO'S OWN
# COMPILE OF A CRATE alone (`CARGO_CRATE_NAME`): a refused `rustc -vV` cargo would keep as rustc's answer, and a build script's own try of
# the compiler as a feature it lacks
tools_yielding() {
  local text='#!/usr/bin/env bash
[ -z "${CARGO_CRATE_NAME:-}" ] || [ ! -e "$L7R_TOOLS_GIVE_WAY" ] || { echo "l7r-tools: $CARGO_CRATE_NAME not begun, the refresh gives way (502 T38)" >&2; exit 1; }
exec "$@"'
  rm -f "$dir/give-way"
  [ -x "$dir/rustc-yield" ] && [ "$(< "$dir/rustc-yield")" = "$text" ] && return 0
  printf '%s\n' "$text" > "$dir/rustc-yield" && chmod +x "$dir/rustc-yield"
}

# tools_cargo: TOOLS_CARGO, the cargo the refresh runs, and TOOLS_REAL, the account's home - resolved as l7r-gate.sh resolves its
# own (464 T105): the seam `L7R_TOOLS_CARGO`, else the account's ~/.cargo/bin/cargo, else PATH's. The account's home is the passwd
# entry's (`L7R_TOOLS_HOME`, a test seam), never $HOME: a refresh started from a process with another HOME and no ~/.cargo/bin on
# PATH ran PATH's `cargo` and failed ('env: cargo: No such file or directory', exit 127, build.log 2026-11-30T04:27:02Z), so the
# tools stayed behind develop
tools_cargo() {
  local _ _u home=
  TOOLS_REAL=${L7R_TOOLS_HOME:-}
  if [ -z "$TOOLS_REAL" ]; then
    while IFS=: read -r _ _ _u _ _ home _; do [ "$_u" = "$UID" ] && { TOOLS_REAL=$home; break; }; done < /etc/passwd
    [ -n "$TOOLS_REAL" ] || TOOLS_REAL=$(getent passwd "$UID" | cut -d: -f6)
  fi
  TOOLS_CARGO=${L7R_TOOLS_CARGO:-}
  [ -n "$TOOLS_CARGO" ] || { [ -x "$TOOLS_REAL/.cargo/bin/cargo" ] && TOOLS_CARGO="$TOOLS_REAL/.cargo/bin/cargo" || TOOLS_CARGO=cargo; }
  return 0
}

# tools_kept <sha>: true where <sha>'s kept build stands whole (`clone` is written last)
tools_kept() { [ -x "$TOOLS/good.$1/l7r-rust" ] && [ -e "$TOOLS/good.$1/clone" ]; }

# tools_passes <directory>: the guard and the gate there run; TOOLS_WHY says which does not
tools_passes() {
  if ! "$1/l7r-guard" --self-check < /dev/null > /dev/null 9>&-; then TOOLS_WHY="failed l7r-guard --self-check"
  elif ! "$1/l7r-gate" --version < /dev/null > /dev/null 9>&-; then TOOLS_WHY="failed l7r-gate --version"
  fi
}

# tools_slot: the slot for the build of STORE_MINE, `tool_store_turn`'s <take>, in tools_build's names
# A BUILD SLOT AND A PHASE LINE (feature 461 T207, `build-slot.sh`): the refresh was the largest build no slot bounded once T62
# landed (T207's census); it takes a wide slot, and is booked as `tool-build` named `l7r-tools` - a test's
# fake cargo takes the machine's slots only where it names its own directory
# ON THE RESERVED TOKENS (477 T689, T707): the lane's runner waits on this build under the tools lock (6+ minutes at ~03:31Z
# 2026-12-17, three hand-ins waiting, compiling at a wide slot's -j 3), so develop's joins the token pool as a critical run does
# AND IN THE CRITICAL SLOT (497 T11): `critical` takes it too, or the refresh waits in line with every builder; staging's build,
# passes none and takes it only while a marked run waits for it (`tools_waited`, 502 T67), asked again at each look in line
tools_slot() {
  local BUILD_SLOT_LEAVE=
  if [ "$branch" = staging ]; then
    BUILD_SLOT_LEAVE=tools_leave
    # PROCESS: NONE - the critical path's own word, no setting
    if tools_waited wait-critical; then critical=1; fi
  fi
  if [ -z "$BUILD_SLOT_REAL${L7R_BUILD_SLOT_DIR:-}" ]; then BUILD_SLOT_FD= BUILD_SLOT_KIND=none BUILD_SLOT_T0= BUILD_SLOT_UNDER=; return 0; fi
  # a move that touched no source of the three has nothing to compile: no slot (489 T47), told against this directory's own last build
  HOME=$TOOLS_REAL build_slot_tell "$tgt/tool/.refresh-began" "$src" "" "$tgt"/tool/{l7r-guard,l7r-gate,l7r-rust}
  L7R_TOOL_BUILD_SLOT=${BUILD_SLOT_TOLD:-${L7R_TOOL_BUILD_SLOT:-}} HOME=$TOOLS_REAL build_slot_take "l7r-tools (pid $$): cargo build --profile tool of $branch's ${sha:0:10}" "" "$clone" l7r-tools tool-build "" "$critical"
}

# tools_compile: STORE_MINE built in <tgt>, checked and each kept in the store; false, and TOOLS_WHY says why, where one is not
tools_compile() {
  local gate=${L7R_TOOL_PHASE_GATE:-} t0 rc b crates=() owner yields=() watch=
  # out of its line for a slot, a token or another's compile, nothing its own to build: it gave way there (502 T38)
  [ "${#STORE_MINE[@]}" -gt 0 ] || { TOOLS_WHY="gave way"; return 1; }
  TOOLS_GAVE=
  for b in "${STORE_MINE[@]}"; do
    case $b in l7r-guard) crates+=(-p l7r_guard) ;; l7r-gate) crates+=(-p l7r_gate) ;; l7r-rust) crates+=(-p l7r_gate_rustc) ;; esac
  done
  t0=$(_build_slot_s "${EPOCHREALTIME/[.,]/}")
  build_slot_began "$tgt/tool/.refresh-began"
  if tools_yielding; then
    yields=(RUSTC_WRAPPER="$dir/rustc-yield" L7R_TOOLS_GIVE_WAY="$dir/give-way")
    tools_watch "$BASHPID" < /dev/null > /dev/null 2>&1 & watch=$!
  fi
  # the gate's build environment (l7r-gate.sh's `plain`, 451 T247): no coverage flag or wrapper a caller's cover run set reaches it
  ( cd "$src" && env -u RUSTFLAGS -u CARGO_ENCODED_RUSTFLAGS -u CARGO_BUILD_RUSTFLAGS -u RUSTDOCFLAGS -u CARGO_ENCODED_RUSTDOCFLAGS \
    -u RUSTC_WORKSPACE_WRAPPER -u RUSTC_WRAPPER -u LLVM_PROFILE_FILE -u CARGO_LLVM_COV -u CARGO_LLVM_COV_SHOW_ENV \
    -u CARGO_LLVM_COV_TARGET_DIR -u CARGO_LLVM_COV_BUILD_DIR RUSTUP_HOME="${RUSTUP_HOME:-$TOOLS_REAL/.rustup}" \
    CARGO_HOME="${CARGO_HOME:-$TOOLS_REAL/.cargo}" CARGO_TARGET_DIR="$tgt" "${yields[@]}" \
    "$cargo" build --profile tool --quiet --manifest-path "$src/rust/Cargo.toml" "${crates[@]}" ) 9>&-
  rc=$?
  [ -z "$watch" ] || { kill "$watch" 2>/dev/null; wait "$watch" 2>/dev/null; }
  [ "$rc" -eq 0 ] || [ -z "$watch" ] || { tools_first "$dir/give-way"; TOOLS_GAVE=$TOOLS_LINE; }
  build_slot_ended "$tgt/tool/.refresh-began" "$rc"
  # the stamp speaks for all three: after a build of some, the next is told wide
  [ "${#STORE_MINE[@]}" -eq 3 ] || rm -f "$tgt/tool/.refresh-began"
  build_slot_drop
  if [ -z "$gate" ] && [ -n "$BUILD_SLOT_REAL" ]; then gate=$tgt/tool/l7r-gate; [ -x "$gate" ] || gate=$TOOLS/good/l7r-gate; fi
  # ONE OWNER (470 T74): the refresh is 464 T62's shared build, filed there - by the mirror clone's fallback (its feature.json) its
  # lines sat in 9 features' logs on 2026-12-02 (358: 95, 464: 252, 471: 109, 474: 34, 475: 28, ...), so a one-feature census missed
  # dc7abca978's and `make task-time F=` booked it to whatever feature started last. `L7R_TOOLS_OWNER` ("<feature> <task>") moves it
  owner=(${L7R_TOOLS_OWNER:-464 T62})
  build_slot_phase "$gate" "$clone" "$t0" "$rc" l7r-tools "${owner[0]:-}" "${owner[1]:-}"
  if [ -n "$TOOLS_GAVE" ]; then TOOLS_WHY="gave way"
  elif [ "$rc" -ne 0 ]; then TOOLS_WHY="did not build (cargo exit $rc; $TOOLS/build.log)"
  else
    for b in "${STORE_MINE[@]}"; do
      if [ ! -x "$tgt/tool/$b" ]; then TOOLS_WHY="built no $b"
      elif [ "$b" = l7r-guard ] && ! "$tgt/tool/$b" --self-check < /dev/null > /dev/null 9>&-; then TOOLS_WHY="failed l7r-guard --self-check"
      elif [ "$b" = l7r-gate ] && ! "$tgt/tool/$b" --version < /dev/null > /dev/null 9>&-; then TOOLS_WHY="failed l7r-gate --version"
      else tool_store_put "$b"; fi
      [ -z "$TOOLS_WHY" ] || break
    done
  fi
  [ -z "$TOOLS_WHY" ] || { tool_store_fail "$TOOLS_WHY"; return 1; }
}

# tools_build <clone> <sha> <branch> <dir> [critical]: <branch>'s <sha> checked out into <dir>/src, built in <dir>/target, checked and
# kept as `good.<sha>`; TOOLS_WHY says why not, empty where it is kept. Run under the branch's lock.
tools_build() {
  local clone=$1 sha=$2 branch=$3 dir=$4 critical=${5:-} src="$4/src" tgt="$4/target" cargo b at new="$TOOLS/new.$3"
  TOOLS_WHY= TOOLS_GAVE=
  tools_cargo; cargo=$TOOLS_CARGO
  echo "l7r-tools: building $branch's ${sha:0:10} from $clone ($(date -u +%FT%TZ)) with cargo $cargo"
  mkdir -p "$src"
  if ! GIT_INDEX_FILE="$dir/src.index" git -C "$clone" --work-tree="$src" read-tree --reset -u "$sha"; then
    TOOLS_WHY="could not be checked out"
  elif ! . "${BASH_SOURCE[0]%/*}/build-slot.sh" || ! . "${BASH_SOURCE[0]%/*}/tool-store.sh"; then
    TOOLS_WHY="could not be built: a library beside ${BASH_SOURCE[0]} is missing"  # never the loop below with its turn undefined
  else
    build_slot_cargo "$cargo"
    # EACH OF THE THREE ASKED OF THE STORE FIRST (497 T90, `tool-store.sh`): the ones some tree built from the same code are copied, one
    # compiling elsewhere is waited for, and cargo builds what is left
    STORE_PLAIN=1  # PROCESS: NONE - `tools_compile` clears the compiler flags itself
    tool_store_open "$src" "$tgt/tool" l7r-guard l7r-gate l7r-rust
    STORE_LEAVE=; [ "$branch" != develop ] || STORE_LEAVE=tools_gives_way
    until tool_store_turn tools_slot; do
      [ "${BUILD_SLOT_OUT:-}" != moved ] || { TOOLS_WHY=moved; break; }
      # which tip compiles, for a marked run's wait (`tools_staging_wait`); in line, none does
      [ "$branch" != staging ] || printf '%s\n' "$sha" > "$dir/compiling"
      tools_compile || break
    done
    [ "$branch" != staging ] || rm -f "$dir/compiling"
  fi
  # from the store, or the target this call built in; checked where they are to be kept
  [ -n "$TOOLS_WHY" ] || { rm -rf "$new" && mkdir -p "$new"; } || TOOLS_WHY="could not be kept"
  for b in l7r-guard l7r-gate l7r-rust; do
    [ -z "$TOOLS_WHY" ] || break
    at=$tgt/tool/$b
    [ -n "${STORE_DONE[$b]:-}" ] || { tool_store_at "$b"; at=$STORE_AT/$b; touch "$STORE_AT"; tool_store_log "$b" "${STORE_WAITED:-served}"; }
    cp "$at" "$new/$b" || TOOLS_WHY="could not be kept"
  done
  [ -n "$TOOLS_WHY" ] || tools_passes "$new"
  [ -z "$TOOLS_WHY" ] || rm -rf "$new"
  [ -z "$TOOLS_WHY" ] || return 1
  # made beside and renamed whole, so no call meets a part of one; the other branch's build of the same commit, kept first, stands
  { printf '{"commit": "%s", "dirty": {}}' "$sha" > "$new/l7r-gate.build.json" \
    && printf '{"commit": "%s", "dirty": {}}' "$sha" > "$new/l7r-rust.build.json" \
    && printf '%s\n' "$sha" > "$new/commit" && printf '%s\n' "$clone" > "$new/clone"; } || { TOOLS_WHY="could not be kept"; return 1; }
  tools_kept "$sha" || rm -rf "$TOOLS/good.$sha"
  mv -T "$new" "$TOOLS/good.$sha" 2>/dev/null || { rm -rf "$new"; tools_kept "$sha"; } || { TOOLS_WHY="could not be kept"; return 1; }
}

# tools_adopt <clone> <from> <sha>: true where <sha>'s tool sources differ from <from>'s in comments alone (`TOOLS_QUIET`), <from>'s kept
# build then copied and kept as <sha>'s, so a tree at <sha> finds one that holds its sources exactly (`tools_may`). Sources that did not
# move at all are left to the build, whose three programs the store then serves
tools_adopt() {
  local clone=$1 from=$2 sha=$3 new="$TOOLS/new.adopt.$BASHPID" b
  tools_kept "$from" && ! git -C "$clone" diff --quiet "$from" "$sha" -- "${TOOLS_SOURCES[@]}" 2>/dev/null \
    && git -C "$clone" "${TOOLS_QUIET[@]}" "$from" "$sha" -- "${TOOLS_SOURCES[@]}" 2>/dev/null || return 1
  rm -rf "$new" && cp -a "$TOOLS/good.$from" "$new" || return 1
  for b in l7r-gate l7r-rust; do printf '{"commit": "%s", "dirty": {}}' "$sha" > "$new/$b.build.json" || return 1; done
  printf '%s\n' "$sha" > "$new/commit" && printf '%s\n' "$clone" > "$new/clone" && rm -rf "$TOOLS/good.$sha" && mv -T "$new" "$TOOLS/good.$sha"
}

# tools_refresh <clone> <sha>: develop's <sha> built and checked (`tools_build`), or its kept build adopted where staging's look made it
# before, and made the good build - or stamped failed, the good build left as it was, with one line saying so. Run under the lock by
# tools_check. 75 where it gave way (502 T38, the header): no build of <sha>, no stamp of a failed one.
tools_refresh() {
  local clone=$1 sha=$2 good=
  tools_first "$TOOLS/good/commit"; good=$TOOLS_LINE
  [ "$good" = "$sha" ] && { printf '%s\n' "$clone" > "$TOOLS/good/clone"; return 0; }
  tools_first "$TOOLS/failed"; [ "$TOOLS_LINE" = "$sha" ] && return 0
  if tools_kept "$sha"; then
    touch "$TOOLS/good.$sha"; printf '%s\n' "$clone" > "$TOOLS/good.$sha/clone"
  elif [ -n "$good" ] && tools_adopt "$clone" "$good" "$sha"; then
    echo "l7r-tools: develop's ${sha:0:10} changes no tool past its comments: ${good:0:10}'s build is its own (516 T51)"
  elif ! tools_build "$clone" "$sha" develop "$TOOLS" critical; then
    if [ -n "$TOOLS_GAVE" ]; then
      echo "l7r-tools: develop's ${sha:0:10} gave way at $(date -u +%FT%TZ) to $(if [ "$TOOLS_GAVE" = lane ]; then echo "a lane step that waits for the tools"; else echo "${TOOLS_GAVE:0:10}, develop's tip since"; fi); its finished crates stay (502 T38)"
      return 75
    fi
    printf '%s\n' "$sha" > "$TOOLS/failed"
    local stay="each tree's own build"; [ -n "$good" ] && stay="develop's ${good:0:10}"
    printf "l7r-tools: develop's %s %s, so it is kept off: the tools stay on %s (feature 464 T62)\n" "${sha:0:10}" "$TOOLS_WHY" "$stay" | tee "$TOOLS/notice"
    return 1
  fi
  # the link swapped in one rename: a call never finds no good build mid-move; the build before is kept (a runner may still run it)
  ln -sfn "good.$sha" "$TOOLS/good.link" && mv -T "$TOOLS/good.link" "$TOOLS/good" || return 1
  tools_prune "$clone" "$sha" "$good"
  rm -f "$TOOLS/failed" "$TOOLS/notice"
  echo "l7r-tools: develop's ${sha:0:10} is the tools' build"
}

# tools_staged <clone> <sha>: staging's <sha> looked at under its lock: the kept build that already holds its tools' sources (a filing
# moves staging and no tool), else one built and kept - never made `good`. `staging/at` says which, or `failed`, not tried again until
# staging moves: each tree standing there then builds its own, and the correctness tier's red is what names the fault. 75 where its build gave way to a newer tip
# (516 T54) and 76 where it left the line for one, neither settled.
tools_staged() {
  local clone=$1 sha=$2 d c kept=
  while IFS= read -r d; do
    tools_first "$d/commit"; c=$TOOLS_LINE
    [ -n "$c" ] && tools_kept "$c" || continue
    git -C "$clone" diff --quiet "$c" "$sha" -- "${TOOLS_SOURCES[@]}" 2>/dev/null && { kept=$c; break; }
    tools_adopt "$clone" "$c" "$sha" && { kept=$sha; echo "l7r-tools: staging's ${sha:0:10} changes no tool past its comments: ${c:0:10}'s build is its own (516 T51)"; break; }
  done < <(printf '%s\n' "$TOOLS/good"; ls -1dt "$TOOLS"/good.*/ 2>/dev/null)
  if [ -z "$kept" ]; then
    if tools_build "$clone" "$sha" staging "$TOOLS/staging"; then
      kept=$sha; echo "l7r-tools: staging's ${sha:0:10} is kept for the trees that stand there"
    elif [ "$TOOLS_WHY" = moved ]; then echo "l7r-tools: staging's ${sha:0:10} left the line, a newer tip to build in its place (502 T67)"; return 76
    elif [ -n "$TOOLS_GAVE" ]; then
      echo "l7r-tools: staging's ${sha:0:10} gave way at $(date -u +%FT%TZ) to ${TOOLS_GAVE:0:10}, staging's tip since; its finished crates stay (516 T54)"
      return 75
    else kept=failed; echo "l7r-tools: staging's ${sha:0:10} $TOOLS_WHY, so each tree there builds its own (495 T36)"; fi
  fi
  printf '%s\n%s\n' "$sha" "$kept" > "$TOOLS/staging/at.new" && mv -f "$TOOLS/staging/at.new" "$TOOLS/staging/at"
  [ "$kept" = "$sha" ] || return 0
  tools_first "$TOOLS/good/commit"; tools_prune "$clone" "$sha" "$TOOLS_LINE"
}

# tools_prune <clone> <sha>...: the kept builds past L7R_TOOLS_KEEP removed, never <sha>'s (the one just made, the good one)
tools_prune() {
  local clone=$1
  shift
  # THE KEPT BUILDS (461 T213): the newest L7R_TOOLS_KEEP (a GUESS knob, 8; never under the two above) stay, so a pool tree whose base
  # is a few tool changes behind develop still matches one (`tools_same`) - 156 of develop's 346 commits in the day to 2026-11-29 23:20Z
  # moved a tool source, so with two kept a tree fell to its own build at its second; each is 56 MB
  # A BUILD A LIVE TREE NAMES IS KEPT besides them (461 T217): the refresh built 13 develop tips in 72 minutes on 2026-11-29/30 (one
  # per ~5.4 min), so the eight lasted about 43 and a tree's stamp outlived its build (the land tree's named 1d58993e0c, evicted by
  # 00:53Z; its next call a full own build; docs/records/measurements/2026-11-30/461-t214-tools-share/). Chosen over a bigger knob, which
  # only moves the horizon: a build any worktree of the clone stands at (HEAD) or whose `.tools-same.*` stamp (under
  # `L7R_TOOLS_TARGETS`, a test seam, else <home>/.cache/l7r-cargo-target, /<the tree's name>/tool/) names is not counted or
  # removed; a removed tree pins nothing. Bounded by the trees: at most three builds a tree, in practice one or two in all.
  local keep=${L7R_TOOLS_KEEP:-8} n=0 pins=" $* " w h f d targets=${L7R_TOOLS_TARGETS:-$HOME/.cache/l7r-cargo-target}
  [ "$keep" -ge 2 ] 2>/dev/null || keep=2
  while read -r w h; do
    case $w in
      worktree) f=$h ;;
      HEAD) [ -d "$f" ] || continue; pins="$pins $h"
        for f in "$targets/${f##*/}"/tool/.tools-same.*; do [ -r "$f" ] && { tools_first "$f"; pins="$pins $TOOLS_LINE"; }; done ;;
    esac
  done < <(git -C "$clone" worktree list --porcelain 2>/dev/null)
  # staging's kept build too (495 T36): develop's spec-only moves each keep a build, eight in ten minutes on 2026-12-19
  [ -r "$TOOLS/staging/at" ] && { read -r w; read -r h; } < "$TOOLS/staging/at" && pins="$pins $h"
  while IFS= read -r d; do
    d=${d%/}
    case " $pins " in *" ${d##*/good.} "*) continue ;; esac
    n=$((n + 1)); [ "$n" -le $((keep - 2)) ] || rm -rf "$d"
  done < <(ls -1dt "$TOOLS"/good.*/ 2>/dev/null)
  return 0
}
