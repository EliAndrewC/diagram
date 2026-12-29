#!/usr/bin/env bash
# tool-store.sh - ONE BUILD OF A TOOL SERVES EVERY TREE THAT NEEDS THE SAME ONE (feature 497 T90; the GM 2026-12-20: "we need to make
# it so that tool builds can be skipped when a binary matching that code already exists"). Sourced by what runs `cargo build --profile
# tool`: `scripts/gates/karo-gate.sh` (its six programs, and karo-gate's areas' since 499 T38), `scripts/hooks/karo-guard.sh`'s detached build and `tool-source.sh`'s refresh.
#
# WHY: each tree built its own. Of 414 tool builds from 2026-12-20T04:00Z to 11:40Z, 147 stood in the promotion's, validation's,
# review and coordinator's trees at a commit, and 115 of them built content an earlier build of that night had; so did 18 of the shared
# copies' 65. `tools_same` (461 T213) shares the kept karo-gate and karo-rust by commit alone: never the guard or an engine, and never a
# tree's build with another tree.
#
# THE KEY is the content a binary is built from: every file of its crate closure (`tools_closure`), the few compiled in from outside it (`tools_outside`), the workspace's manifest (the
# profile), the lockfile, cargo's configuration and the toolchain. Files a tool build never reads - `tests/`, `tests.rs`, `*_tests.rs`,
# `guide/`, `*.md` - are left out, so an edit of a test owes no build. So is what the lockfile and the manifest say of other crates
# (`tool_store_shared`, 501 T97). WHAT HOLDS THAT TRUE: a build is kept only where cargo's own list
# of its sources (`<binary>.d`) names no file of the tree the key lacks, and where no keyed file moved while it compiled; a build that
# fails either is run by its tree and never kept, `unkept` in the log. An edited tree's build is kept as any other: its key is its edit's.
#
# THE STORE, under TOOLS (`tools_at`): `store/<binary>.<key>/` holds the binary, its `.d`, the tree it was built in and its size, made
# beside and renamed whole; `<binary>.<key>.lock` is held by the launcher compiling it. A hit is COPIED into the asking tree's target,
# so whatever reads `<target>/tool/<binary>` reads what that tree's cargo would have left; `<binary>.served` says cargo did not, since
# cargo's state there is older (`build_slot_tell` must not call the next build short by it). A panic's message names the tree that built.
#
# A BUILD UNDER WAY IS WAITED FOR, AND ONLY ONE THAT COMPILES: the lock is taken with the compiler token, never before it, so no call
# waits behind another that itself stands in line, for a slot or a token. A call in line leaves it when its binary is kept or begins to compile elsewhere
# (`build_slot_take`'s BUILD_SLOT_STORE). Where that build fails, the waiting call builds and prints its own errors.
#
# `store/asks.log` has a line an ask: time, tree, binary, key, `served`, `waited`, `built`, `unkept`, `unserved` or `failed`, the
# outermost make's goal (`KARO_MAKE_GOAL`, the Makefile's; `-` where no make ran it), the tree's task (`tool_store_task`) - the last two
# since 499 T33 - and why, for `unkept` (`tool_store_why`), `unserved` (a kept build not copied out) and `failed` (the launcher's
# reason, 499 T29), `-` on every other line. WHY
# (499 T86): test-karo-gate.13.sh's refresh case went red twice under the lane's load (2026-12-21 03:27Z and 05:02Z), its guard's build
# unkept or unserved, and the log could not say which: 221 runs of it here (2026-12-21) never failed. It was `moved` (501 T25, `tool_store_open`).
# PROCESS: TOOL_BUILD_SHARED_BY_CONTENT.one_build_serves_all

declare -F tools_closure > /dev/null || . "${BASH_SOURCE[0]%/*}/tool-source.sh"

# tool_store_list <tree> <binary>: STORE_LIST, the keyed files from the tree's root, sorted; false for a binary with no crate here
tool_store_list() {
  local tree=$1 crate
  case $2 in
    karo-gate) crate=rust/gate ;; karo-rust) crate=rust/gate/crates/rustc ;; karo-guard) crate=rust/guard ;;
    # each area's program of the gate (499 T38), keyed by its own crate's closure, so an edit of another area keeps its key
    karo-gate-*) crate=rust/gate/programs/${2#karo-gate-} ;;
    l7r-building-maps) crate=rust/building_maps ;; hamlet) crate=rust/phases ;;
    l7r-browser) crate=rust/browser ;; l7r-embed) crate=rust/embed ;;
    karo-*-*) crate=${2#karo-}; crate=${crate/-//}; crate=rust/${crate//-/_} ;;  # a project's own (`tools_side_paths`)
    *) return 1 ;;
  esac
  [ -d "$tree/$crate" ] || return 1
  tools_closure "$tree" "$crate"; tools_outside "$tree"
  # built on another repository's crates (S2833): that one's workspace settles their dependencies' versions and features
  local d others=(); for d in "${TOOLS_PATHS[@]}"; do [ "${d#"$tree"/}" != "$d" ] || { others=("${d%%/rust/*}/rust/Cargo.toml"); break; }; done
  STORE_LIST=$(cd "$tree" 2>/dev/null && find "${TOOLS_PATHS[@]#"$tree"/}" "${TOOLS_OUTSIDE[@]#"$tree"/}" rust/Cargo.toml rust/Cargo.lock .cargo/config.toml rust-toolchain \
    rust-toolchain.toml "${others[@]}" \( -type d \( -name tests -o -name guide \) -prune \) -o -type f ! -name tests.rs ! -name '*_tests.rs' ! -name '*.md' -print 2>/dev/null \
    | LC_ALL=C sort -u)
  [ -n "$STORE_LIST" ] || return 1
  d=$(tool_store_named "$tree") && [ -z "$d" ] || STORE_LIST=$(printf '%s\n' "$STORE_LIST" "$d" | LC_ALL=C sort -u)
}

# tool_store_named <tree>: the files of STORE_LIST's crates that bear a test's name, `*_tests.rs`, but that a program's module names with no
# `#[cfg(test)]` over it. WHY (S2854): `lane_tier/src/snapshot/git_tests.rs` is one; left out by its name, it made every build of
# karo-gate `unkept`, 646 of the refresh's 735 asks in the day to 2026-12-29T15:43Z
tool_store_named() {
  ( cd "$1" && grep '\.rs$' <<< "$STORE_LIST" | xargs -r -d '\n' awk '
      FNR == 1 { gate = "" }
      /^[ \t]*#\[/ { gate = gate $0; next }
      /^[ \t]*(pub(\([a-z]+\))? )?mod [a-z0-9_]+_tests;/ && gate !~ /test/ {
        name = $0; sub(/;.*/, "", name); sub(/.*mod /, "", name); at = FILENAME
        if (at ~ /\/(lib|main|mod)\.rs$/) sub(/\/[^\/]*$/, "", at); else sub(/\.rs$/, "", at)
        print at "/" name ".rs" }
      { gate = "" }' | while IFS= read -r f; do [ ! -f "$f" ] || printf '%s\n' "$f"; done )
}

# tool_store_shared <tree>: the workspace's lockfile and manifest less what no build of the crates in TOOLS_PATHS reads: the lockfile's
# block of each workspace crate outside them (one with no `source`; a crate's own block names the versions it took), and the manifest's
# comments, member list, lints and `dev` profiles. WHY (501 T97): with the two files keyed whole, any crate's new dependency re-keyed
# every binary - `rust/Cargo.lock` moved in 25 commits of the week to 2026-12-22 - so a tree's first archive search compiled the
# embedder again, over 3 minutes on 2026-12-22T14:36Z, its own sources unmoved
tool_store_shared() {
  local lock=$1/rust/Cargo.lock toml=$1/rust/Cargo.toml
  [ ! -r "$lock" ] || awk '
    function out() { if (sourced || name in own) printf "%s", block; block = name = ""; sourced = 0 }
    FILENAME != ARGV[ARGC - 1] { if (/^name *=/ && !(FILENAME in read)) { read[FILENAME]; gsub(/^name *= *"|".*/, ""); own[$0] }; next }
    /^\[\[package\]\]/ { out() }
    { block = block $0 "\n" }
    /^name = / { name = $3; gsub(/"/, "", name) }
    /^source = / || /^version = [0-9]/ { sourced = 1 }
    END { out() }' "${TOOLS_PATHS[@]/%//Cargo.toml}" "$lock" || return 1
  [ ! -r "$toml" ] || awk '
    /^[ \t]*(#|$)/ { next }
    /^\[/ { skip = /^\[(workspace\.lints|profile\.dev)[].]/ }
    !skip && !/^members *=/' "$toml"
}

# tool_store_hash <tree> <binary>: STORE_HASH, the key; empty where there is none: no crate, no toolchain to name, or a compiler flag,
# wrapper or profile set in the environment, which the key does not hold (karo-gate.sh and the refresh clear the first two themselves
# and say so by STORE_PLAIN=1)
tool_store_hash() {
  local tree=$1 home sum
  STORE_HASH=
  [ -z "${!CARGO_PROFILE_TOOL@}" ] || return 1
  [ -n "${STORE_PLAIN:-}" ] || [ -z "${RUSTFLAGS:-}${CARGO_ENCODED_RUSTFLAGS:-}${CARGO_BUILD_RUSTFLAGS:-}${RUSTC_WORKSPACE_WRAPPER:-}${RUSTC_WRAPPER:-}" ] || return 1
  tools_cargo; home=$TOOLS_REAL
  local rustup=${RUSTUP_HOME:-$home/.rustup} cargo=${CARGO_HOME:-$home/.cargo}
  [ -r "$rustup/settings.toml" ] && tool_store_list "$tree" "$2" || return 1
  sum=$(
    set -o pipefail
    { printf '%s\n' "$2" "${RUSTUP_TOOLCHAIN:-}"
      cat "$rustup/settings.toml" "$rustup"/update-hashes/* "$cargo/config" "$cargo/config.toml" 2>/dev/null
      tool_store_shared "$tree" && cd "$tree" \
        && printf '%s\n' "$STORE_LIST" | grep -vxF -e rust/Cargo.lock -e rust/Cargo.toml | xargs -d '\n' sha256sum; } | sha256sum
  ) || return 1
  STORE_HASH=${sum%% *}
}

# tool_store_none <tree> <tool directory> <binary>...: no store asked (STORE_ON empty): the launcher builds each <binary> as it did before one
tool_store_none() {
  STORE_TREE=$1 STORE_OUT=$2 STORE_ON= STORE_WAITED= STORE_MINE=() STORE_LEFT=()
  shift 2
  STORE_BINS=("$@")
  declare -gA STORE_KEYS=() STORE_FDS=() STORE_DONE=() STORE_LISTS=()
}

# tool_store_open <tree> <tool directory> <binary>...: the ask begun for <binary>s a launcher would build in <tree> into <tool directory>;
# TOOLS set before. STORE_KEYS holds each one's key. With any unkeyed, none is asked.
tool_store_open() {
  local b end
  tool_store_none "$@"
  [ -n "${TOOLS:-}" ] || return 0
  STORE=$TOOLS/store
  shift 2
  mkdir -p "$STORE" "$STORE_OUT" 2>/dev/null || return 0
  # THE LOOK'S TIME IS THE FILE CLOCK'S OWN, and nothing is read until that clock has moved past it: a file written before the look is
  # never newer than it, one written from here on always is. WHY (501 T25): stamped a hundredth of a second early, the look read a
  # checkout that had just ended as `moved`, so the refresh's build of it was not kept (2 of 35 runs, 2026-12-24, at load 29 to 44)
  STORE_LOOK=$STORE_OUT/.store-look.${STORE_BINS[0]}
  { : > "$STORE_LOOK"; } 2>/dev/null || return 0
  end=$((SECONDS + 2))  # PROCESS: GUESS - a clock that stands still past it: no store asked
  until { : > "$STORE_LOOK.next"; } 2>/dev/null && [ "$STORE_LOOK.next" -nt "$STORE_LOOK" ]; do [ "$SECONDS" -lt "$end" ] || return 0; done
  for b in "$@"; do
    tool_store_hash "$STORE_TREE" "$b" || return 0
    STORE_KEYS[$b]=$STORE_HASH STORE_LISTS[$b]=$STORE_LIST
  done
  # PROCESS: GUESS - how long a call waits on another's compile, the shared builds' own wait (`tools_develop_wait`)
  STORE_ON=1 STORE_END=$((SECONDS + ${KARO_TOOLS_WAIT_SECS:-1800}))
}

# tool_store_at <binary>: STORE_AT, its place in the store; tool_store_kept <binary>: true where it stands there whole
tool_store_at() { STORE_AT=$STORE/$1.${STORE_KEYS[$1]}; }
tool_store_kept() {
  local size
  tool_store_at "$1"
  { read -r size < "$STORE_AT/size"; } 2>/dev/null && [ -x "$STORE_AT/$1" ] && [ "$(stat -c %s "$STORE_AT/$1" 2>/dev/null)" = "$size" ]
}

# tool_store_log <binary> <outcome> [why]: the ask's line; the file moved aside past 1 MiB
tool_store_log() {
  local f=$STORE/asks.log why=${3:-}
  why=${why//[$'\t\n']/ }  # one field: a tab or a line break in a launcher's reason would split the line
  # PROCESS: GUESS - the log's size, about a week of asks
  [ "$(stat -c %s "$f" 2>/dev/null || echo 0)" -lt 1048576 ] || mv -f "$f" "$f.1"
  printf '%s\t%s\t%s\t%s\t%s\t%s\t%s\t%s\n' "$(date -u +%FT%TZ)" "$STORE_TREE" "$1" "${STORE_KEYS[$1]}" "$2" "${KARO_MAKE_GOAL:--}" \
    "$(tool_store_task "$STORE_TREE")" "${why:--}" >> "$f"
} 2>/dev/null

# tool_store_task <tree>: the task the tree is held for, read from its branch as the ask stood - `task/<feature>-<tasks>` (a pool tree's,
# 463 T158) as `<feature>-<tasks>`, any other branch by its name, `-` for a detached HEAD. WHY (499 T33): 499 T31 joined the asks to their
# tasks after the fact from holds.jsonl and the trees' reflogs, and 21 of 61 builds could not be read once their trees were gone
tool_store_task() {
  local b
  b=$(git -C "$1" symbolic-ref --short -q HEAD 2>/dev/null) || b=
  b=${b#task/}
  printf '%s' "${b:--}"
}

# tool_store_serve <binary>: the kept build copied into the tree's own target, its time the look's; false where it is not kept or cannot
# be copied, and then the store is off for this call
tool_store_serve() {
  # `from` set empty and the read joined by `&&` (499 T86): a kept build missing its `tree` read on into `$from` unset, and under the
  # launchers' `set -u` the call ended there, exit 1 with nothing printed
  local b=$1 to=$STORE_OUT/$1 from=
  [ -n "$STORE_ON" ] && tool_store_kept "$b" || return 1
  if { IFS= read -r from < "$STORE_AT/tree" && cp "$STORE_AT/$b" "$to.store.$$" && sed "s|$from/|$STORE_TREE/|g" "$STORE_AT/$b.d" > "$to.d.store.$$" \
    && touch -r "$STORE_LOOK" "$to.store.$$" && : > "$to.served" && mv -f "$to.d.store.$$" "$to.d" && mv -f "$to.store.$$" "$to" \
    && rm -f "$to.began.said" && touch -r "$STORE_LOOK" "$to.began"; } 2>/dev/null; then
    # what the manifests say goes beside the look's time (S161), but where one was written since the look: the kept build is not of it
    declare -F build_slot_said > /dev/null || . "${BASH_SOURCE[0]%/*}/build-slot.sh"
    build_slot_said "$to.began" "$STORE_TREE"
    [ -z "$(_build_slot_manifests "$STORE_TREE" -cnewer "$STORE_LOOK")" ] || rm -f "$to.began.said"
    touch "$STORE_AT" 2>/dev/null  # the last use, by which `tool_store_prune` keeps
    tool_store_log "$b" "${STORE_WAITED:-served}"
    return 0
  fi
  rm -f "$to.store.$$" "$to.d.store.$$"; tool_store_log "$b" unserved copy; STORE_ON=
  return 1
}

# tool_store_left: STORE_LEFT, the binaries neither kept nor built by this call
tool_store_left() {
  local b
  STORE_LEFT=()
  for b in "${STORE_BINS[@]}"; do [ -n "${STORE_DONE[$b]:-}" ] || { [ -n "$STORE_ON" ] && tool_store_kept "$b"; } || STORE_LEFT+=("$b"); done
}

# tool_store_settled: true where nothing is left for this call to build now: each one left is kept, or another launcher compiles it.
# `build_slot_take` asks it at each look while it waits. True too where STORE_LEAVE, the launcher's own question, says to leave the line (502
# T38, `tools_gives_way`: a refresh gives way there as it does between two crates).
tool_store_settled() {
  local b
  [ -z "${STORE_LEAVE:-}" ] || ! "$STORE_LEAVE" || return 0
  [ -n "$STORE_ON" ] || return 1
  tool_store_left
  for b in "${STORE_LEFT[@]}"; do
    tool_store_at "$b"; [ -e "$STORE_AT.lock" ] && ! flock -n -s "$STORE_AT.lock" true 2>/dev/null || return 1
  done
}

# tool_store_claim: STORE_MINE, the binaries left whose locks this call took - its own to build; false where it took none.
# `build_slot_take` asks it once it holds its slot and its compiler token, before the slot's mark. With the store off, every one left is its own.
tool_store_claim() {
  local b fd
  STORE_MINE=(); tool_store_left
  for b in "${STORE_LEFT[@]}"; do
    if [ -n "$STORE_ON" ]; then
      tool_store_at "$b"
      { exec {fd}<> "$STORE_AT.lock"; } 2>/dev/null || { STORE_MINE+=("$b"); continue; }
      # kept between the look and the lock: not built again
      if ! flock -n "$fd" 2>/dev/null || tool_store_kept "$b"; then exec {fd}>&-; continue; fi
      STORE_FDS[$b]=$fd
    fi
    STORE_MINE+=("$b")
  done
  [ "${#STORE_MINE[@]}" -gt 0 ]
}

# tool_store_turn <take>: true once every binary is kept or built; false where STORE_MINE is this call's to build now, under the slot
# <take>, the launcher's own function around `build_slot_take`, took - or empty, where STORE_LEAVE says to leave
tool_store_turn() {
  local b rc
  while :; do
    tool_store_left; [ "${#STORE_LEFT[@]}" -gt 0 ] || return 0
    [ -z "${STORE_LEAVE:-}" ] || ! "$STORE_LEAVE" || { STORE_MINE=(); return 1; }
    if tool_store_settled; then
      [ "${#STORE_LEFT[@]}" -gt 0 ] || return 0
      [ -n "$STORE_WAITED" ] || echo "l7r-tools: waiting for ${STORE_LEFT[*]}, which another tree is building from the same code (497 T90)" >&2
      STORE_WAITED=waited
      for b in "${STORE_LEFT[@]}"; do
        tool_store_at "$b"
        # a second at a time, STORE_LEAVE asked between
        while [ "$SECONDS" -lt "$STORE_END" ]; do
          flock -s -E 75 -w 1 "$STORE_AT.lock" true 2>/dev/null; rc=$?
          [ "$rc" -eq 75 ] || break
          [ -z "${STORE_LEAVE:-}" ] || ! "$STORE_LEAVE" || break 2
        done
        [ "$SECONDS" -lt "$STORE_END" ] && [ "$rc" -eq 0 ] || { STORE_ON=; break; }
      done
      continue
    fi
    STORE_MINE=() BUILD_SLOT_OUT=
    BUILD_SLOT_STORE=$STORE_ON "$1"
    [ -z "$BUILD_SLOT_OUT" ] || { STORE_WAITED=waited; continue; }
    # a call that needed no slot claims here
    [ "${#STORE_MINE[@]}" -gt 0 ] || tool_store_claim || { build_slot_drop; continue; }
    return 1
  done
}

# tool_store_put <binary>: this call's green build of <binary> kept, where its sources are the key's own, and its lock let go; done either way
tool_store_put() {
  local b=$1 bin=$STORE_OUT/$1 new
  STORE_DONE[$b]=1; rm -f "$bin.served"
  [ -n "$STORE_ON" ] || return 0
  tool_store_at "$b"; new=$STORE/new.$b.$$
  tool_store_why "$b"
  if [ -z "$STORE_WHY" ] && { rm -rf "$new" && mkdir "$new" && cp "$bin" "$new/$b" && cp "$bin.d" "$new/$b.d" \
      && printf '%s\n' "$STORE_TREE" > "$new/tree" && stat -c %s "$bin" > "$new/size"; } 2>/dev/null \
    && { rm -rf "$STORE_AT"; mv -T "$new" "$STORE_AT"; } 2>/dev/null; then
    tool_store_log "$b" built; tool_store_prune "$b"
  else
    rm -rf "$new"; tool_store_log "$b" unkept "${STORE_WHY:-copy}"
  fi
  tool_store_free "$b"
}

# tool_store_why <binary>: STORE_WHY, the first reason this call's build of <binary> may not be kept, empty where it may: cargo's list of
# its sources unread or naming none of the tree (`no-list`), a source there the key lacks (`unkeyed <file>`), a keyed file written since
# the look (`moved <file>`), or the key read again unequal (`key`); `tool_store_put` says `copy` where the store would not take it
tool_store_why() {
  local b=$1 bin=$STORE_OUT/$1 line listed f
  STORE_WHY=no-list
  { read -r line < "$bin.d"; } 2>/dev/null && [[ $line != *\\* ]] \
    && listed=$(tr ' ' '\n' <<< "${line#*: }" | xargs -d '\n' realpath -ms | sed -n -e "s|^$STORE_TREE/||p" -e "\|^$TOOLS/running/source/|p" | LC_ALL=C sort -u) \
    && [ -n "$listed" ] || return 0
  f=$(LC_ALL=C comm -23 <(printf '%s\n' "$listed") <(printf '%s\n' "${STORE_LISTS[$b]}") | head -n 1)
  STORE_WHY="unkeyed $f"; [ -z "$f" ] || return 0
  f=$(tool_store_newer "$b")
  STORE_WHY="moved $f"; [ -z "$f" ] || return 0
  STORE_WHY=key
  tool_store_hash "$STORE_TREE" "$b" && [ "$STORE_HASH" = "${STORE_KEYS[$b]}" ] || return 0
  STORE_WHY=
}

# tool_store_newer <binary>: the first keyed file written since the look, if any: the key was read before the compile, and a file edited
# and put back while it ran would hash the same. By the time of its last change, which `cp -p` cannot set back (S1880); and by that of each
# directory above it, which `mv` changes alone (S1889). An entry added there meanwhile reads the same: that build is only not kept
tool_store_newer() {
  local f d files own=() others=(); local -A dirs=()
  mapfile -t files <<< "${STORE_LISTS[$1]}"
  for f in "${files[@]}"; do
    [[ $f != /* ]] || { others+=("$f"); continue; }  # the running build's: written once, and moved with its link
    own+=("$STORE_TREE/$f"); d=$f; while [[ $d == */* ]]; do d=${d%/*}; [ -z "${dirs[$d]:-}" ] || break; dirs[$d]=1; done
  done
  for d in "${!dirs[@]}"; do own+=("$STORE_TREE/$d"); done
  f=$(find "${own[@]}" "${others[@]}" -cnewer "$STORE_LOOK" -print -quit 2>/dev/null)
  [ -z "$f" ] || printf '%s\n' "${f#"$STORE_TREE/"}"
  return 0
}

# tool_store_free <binary>: its lock let go
tool_store_free() {
  local fd=${STORE_FDS[$1]:-}
  [ -z "$fd" ] || exec {fd}>&-
  unset "STORE_FDS[$1]"
}

# tool_store_fail <why>: this call's build failed, <why> the launcher's reason (`cargo exit 101: rust/x.rs`, `limit 600 s`), logged on each
# binary's `failed` line (499 T29: 70 such lines to 2026-12-21 named none); each lock it holds let go, so a waiting call builds and prints
# its own errors
tool_store_fail() {
  local b
  for b in "${STORE_MINE[@]}"; do
    [ -z "$STORE_ON" ] || [ -n "${STORE_DONE[$b]:-}" ] || tool_store_log "$b" failed "${1:-}"
    tool_store_free "$b"
  done
}

# tool_store_prune <binary>: its kept builds unused for KARO_TOOLS_STORE_HOURS removed, but never the newest KARO_TOOLS_STORE_KEEP by last
# use, and always those past the newest KARO_TOOLS_STORE_MOST; and its locks unused for a day. WHY BY AGE (501 T19): a count alone, 12,
# removed 32 builds asked again within 7 hours (3.44 days to 2026-12-23), up to 61 builds of their program later on a busy day.
# SET FOR EVERY TREE AT ONCE, no commit (the GM's RN-222): `echo '6 8 64' > ~/.cache/l7r-tools/store/keep`, the newest, the hours and the
# most; a file that is not three whole numbers from 1 up is passed over, and a variable of a call's own stands over it
# PROCESS: TOOL_BUILD_SHARED_BY_CONTENT.kept_by_last_use
tool_store_prune() {
  # replayed on asks.log, the three avoid those 32 and hold 7.8 GB at the busiest, against 3.5 for the count of 12
  # all three GUESSES (docs/process/audits/build-slot/part-7.md, "The tool store keeps by last use")
  # PROCESS: TOOL_BUILD_SHARED_BY_CONTENT.kept_by_last_use
  local keep=${KARO_TOOLS_STORE_KEEP:-6} hours=${KARO_TOOLS_STORE_HOURS:-8} most=${KARO_TOOLS_STORE_MOST:-64} at d n=0 old set=
  { read -r set < "$STORE/keep"; } 2>/dev/null
  if [[ $set =~ ^([1-9][0-9]*)\ ([1-9][0-9]*)\ ([1-9][0-9]*)$ ]]; then
    keep=${KARO_TOOLS_STORE_KEEP:-${BASH_REMATCH[1]}} hours=${KARO_TOOLS_STORE_HOURS:-${BASH_REMATCH[2]}} most=${KARO_TOOLS_STORE_MOST:-${BASH_REMATCH[3]}}
  fi
  old=$((EPOCHSECONDS - hours * 3600))
  while read -r at d; do
    n=$((n + 1))
    [ "$n" -le "$keep" ] || { [ "$n" -le "$most" ] && [ "$at" -ge "$old" ]; } || rm -rf "$d"
  done < <(stat -c '%Y %n' "$STORE/$1".*/ 2>/dev/null | sort -rn)
  find "$STORE" -maxdepth 1 -name "$1.*.lock" -mtime +0 -delete 2>/dev/null
  return 0
}

# shared_cache_on <tree> <target> <home>: SHARED_CACHE, what a builder's own tool build has in its environment, so that it writes the
# libraries the tests write and reads those another tree compiled (`rustc/src/rustc/shared.rs`, S1947). The tests' wrapper where it is
# there; and the cache's settings where a kept karo-rust knows the step and starts a server, which `shared_cache_off <tree> <target>
# <home>` stops, its counts written. A setting is a line `NAME=value`: a program that answers otherwise is not believed.
# PROCESS: RUST_BUILD_SETTINGS.unchanged_from_cache
shared_cache_on() {
  local said
  SHARED_CACHE=()
  [ -x "$2/one-path.sh" ] || return 0
  SHARED_CACHE=(RUSTC_WRAPPER="$2/one-path.sh")
  mapfile -t said < <(shared_cache_ask "$@" on)
  case ${said[0]:-} in [A-Z]*=*) SHARED_CACHE=("${said[@]}") ;; esac
}
shared_cache_off() {
  local s
  for s in "${SHARED_CACHE[@]}"; do
    case $s in SCCACHE_SERVER_UDS=*) shared_cache_ask "$@" off "${s#*=}" ;; esac
  done
  SHARED_CACHE=()
}
# shared_cache_ask <tree> <target> <home> <word>...: the kept karo-rust nearest the tree's HEAD, asked `tool-cache <word>...`. The server it
# starts outlives this call, so it is handed none of the caller's locks or slots
shared_cache_ask() (
  tools_at "$3"; tools_nearest "$1" karo-rust || exit 0
  for f in /proc/"$BASHPID"/fd/*; do f=${f##*/}; case $f in 0|1|2|255) ;; *) eval "exec $f>&-" ;; esac; done
  # PROCESS: GUESS - a minute is past the asking's longest under load: it reads the tree's manifests and its change
  HOME=$3 KARO_GATE_TREE=$1 CARGO_TARGET_DIR=$2 timeout 60 "$TOOLS/good.$TOOLS_SHA/karo-rust" tool-cache "${@:4}" < /dev/null 2> /dev/null
  exit 0
)
