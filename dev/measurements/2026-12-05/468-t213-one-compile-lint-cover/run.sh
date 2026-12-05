#!/usr/bin/env bash
# 468 T213: one run of one variant over a crate group, under one wide build slot, timed and memory-sampled.
# usage: 468-t213-run.sh <variant> <target dir> <out prefix> <crate dir>...
#   variant: cover | both | bothwarn | lint | rest
#   cover    - cargo test --no-run --lib -p <each> (-j 10 for 10+ crates), coverage flags through RUSTC_WORKSPACE_WRAPPER (cover.rs)
#   both     - the same build, the wrapper exec'ing clippy-driver with CLIPPY_ARGS -D warnings --no-deps
#   bothwarn - the same, plus --cap-lints warn (lints reported, the build not failed)
#   lint     - each crate's lint passes as lint.rs runs them (all-targets; all-targets all-features; --lib where it names itself), every pass run
#   rest     - passes 2 and 3 alone
set -u
variant=$1 target=$2 out=$3; shift 3
crates=("$@")
tree=/diagram/.worktrees/b2
rust=$tree/rust
mkdir -p "$target"
export CARGO_TARGET_DIR=$target
source "$tree/scripts/hooks/lib/build-slot.sh"

names_itself() { awk '/^\[dev-dependencies\]/{f=1;next} /^\[/{f=0} f && /path *= *"\."/{print "y"}' "$1/Cargo.toml" | head -1; }
pkg() { grep -m1 '^name' "$1/Cargo.toml" | cut -d'"' -f2; }

sum_rss() { # summed RSS and RssAnon (KiB) of every descendant of $1
  local pids p a=0 r=0 v
  pids=$(ps -eo pid=,ppid= | awk -v root="$1" '{p[$1]=$2} END {for (k in p) { x=k; while (x in p && x!=root && x>1) x=p[x]; if (x==root) print k }}')
  for p in $pids; do
    v=$(awk '/^VmRSS/{r=$2} /^RssAnon/{a=$2} END{print r+0, a+0}' /proc/$p/status 2>/dev/null) || continue
    r=$((r + ${v% *})); a=$((a + ${v#* }))
  done
  echo "$r $a"
}
count_kind() { ps -eo ppid=,comm= | grep -cE "$1" ; }

work() {
  cd "$tree" || exit 1
  case $variant in
    cover|both|bothwarn)
      local env_lines
      env_lines=$(cargo llvm-cov show-env --manifest-path "$rust/${crates[0]}/Cargo.toml" 2>/dev/null)
      while IFS= read -r line; do
        line=${line#export }; k=${line%%=*}; v=${line#*=}; v=${v#\'}; v=${v%\'}; v=${v#\"}; v=${v%\"}
        [ -n "$k" ] && export "$k=$v"
      done <<< "$env_lines"
      local flags="-C instrument-coverage --cfg=coverage --cfg=trybuild_no_target" rest=$RUSTFLAGS f
      for f in "-C instrument-coverage" "--cfg=coverage" "--cfg=trybuild_no_target"; do rest=${rest//$f/}; done
      export RUSTFLAGS=$(echo $rest)
      local wrap=$target/instrument.sh
      case $variant in
        cover) printf '#!/bin/sh\nexec "$@" %s\n' "$flags" > "$wrap" ;;
        both) printf '#!/bin/sh\nexec clippy-driver "$@" %s\n' "$flags" > "$wrap"
              export CLIPPY_ARGS="-D__CLIPPY_HACKERY__warnings__CLIPPY_HACKERY__--no-deps__CLIPPY_HACKERY__" ;;
        bothwarn) printf '#!/bin/sh\nexec clippy-driver "$@" %s --cap-lints warn\n' "$flags" > "$wrap"
              export CLIPPY_ARGS="-D__CLIPPY_HACKERY__warnings__CLIPPY_HACKERY__--no-deps__CLIPPY_HACKERY__" ;;
      esac
      chmod 755 "$wrap"; export RUSTC_WORKSPACE_WRAPPER=$wrap
      local args=(test --no-run --lib --quiet --message-format=json-render-diagnostics --manifest-path "$rust/${crates[0]}/Cargo.toml") c
      for c in "${crates[@]}"; do args+=(-p "$(pkg "$rust/$c")"); done
      [ ${#crates[@]} -ge 10 ] && args+=(-j 10)
      local t0=$EPOCHREALTIME
      cargo "${args[@]}" > "$out.stdout" 2> "$out.stderr"; local rc=$?
      echo "step build rc=$rc wall=$(echo "$EPOCHREALTIME - $t0" | bc)" >> "$out.steps"
      return $rc ;;
    lint|lintwarn|rest|restmin)
      local rc=0 c p
      local capw=; [ "$variant" = lintwarn ] && capw="--cap-lints warn"
      for c in "${crates[@]}"; do
        local passes=("--all-targets" "--all-targets --all-features")
        [ -n "$(names_itself "$rust/$c")" ] && passes+=("--lib")
        [ "$variant" = rest ] && passes=("${passes[@]:1}")
        if [ "$variant" = restmin ]; then case $c in
          gate|browser|embed) passes=("--lib --bins") ;;
          gate/crates/rustc) passes=("--bins") ;;
          gate/crates/pool) passes=("--bins" "--all-targets --all-features") ;;
          mode_a) passes=("--lib --bins" "--all-targets --all-features") ;;
          gate/crates/archive|gate/crates/core|gate/crates/owed|gate/crates/registry|gate/crates/research) passes=("--lib") ;;
          *) passes=() ;;
        esac; fi
        for p in "${passes[@]}"; do
          local t0=$EPOCHREALTIME
          # shellcheck disable=SC2086
          cargo clippy --quiet $p --message-format=json-render-diagnostics --manifest-path "$rust/$c/Cargo.toml" -- -D warnings --no-deps $capw > /dev/null 2>> "$out.stderr"; local r=$?
          echo "step $c [$p] rc=$r wall=$(echo "$EPOCHREALTIME - $t0" | bc)" >> "$out.steps"
          [ $r -ne 0 ] && rc=1
        done
      done
      return $rc ;;
  esac
}

: > "$out.steps"; : > "$out.stderr"
build_slot_take "468-t213 $variant" 900 "$tree" "468-t213-$variant" "measure"
echo "slot kind=$BUILD_SLOT_KIND waited=${BUILD_SLOT_T0:-}..${BUILD_SLOT_T1:-}" >> "$out.steps"
t0=$EPOCHREALTIME
( work ) & pid=$!
peak=0 peaka=0
while kill -0 "$pid" 2>/dev/null; do
  read -r s sa < <(sum_rss "$pid"); [ "${s:-0}" -gt "$peak" ] && peak=$s; [ "${sa:-0}" -gt "$peaka" ] && peaka=$sa
  sleep 0.5
done
wait "$pid"; rc=$?
wall=$(echo "$EPOCHREALTIME - $t0" | bc)
build_slot_drop
# children's CPU (user+sys), the subshell's waited descendants
times > "$out.times"
read -r cu cs < <(tail -1 "$out.times" | tr "ms" "  " | awk "{print \$1*60+\$2, \$3*60+\$4}")
echo "result variant=$variant rc=$rc wall_s=$wall cpu_user_s=$cu cpu_sys_s=$cs peak_rss_gib=$(echo "scale=2; $peak/1048576" | bc) peak_anon_gib=$(echo "scale=2; $peaka/1048576" | bc)" | tee -a "$out.steps"
