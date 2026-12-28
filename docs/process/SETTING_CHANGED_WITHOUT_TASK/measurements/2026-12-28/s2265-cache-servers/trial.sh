#!/bin/sh
# Does a build take longer from a compiler-cache server started on 4 cores (22 threads), then given all, than from one on all of them (46)?
# trial.sh <clone> <scratch prefix> <pairs>: one build fills a cache of the trial's own, then <pairs> pairs of builds take everything
# from it, the order turned at each pair, each from an empty target directory and a server of its own. Then the same with nothing in it.
T=$1 W=$2 N=$3; X=$HOME/.cache/l7r-sccache/0.23.0/sccache
export SCCACHE_CLIENT_SIDE=1 SCCACHE_IDLE_TIMEOUT=600 SCCACHE_ALLOW_INCREMENTAL=cache SCCACHE_BASEDIRS=$T:$W-tgt CARGO_TARGET_DIR=$W-tgt
unset SCCACHE_LOG; export RUSTC_WRAPPER=$X
one() { # label form cache
  rm -rf "$W-tgt"; export SCCACHE_DIR=$3 SCCACHE_SERVER_UDS=$W-$2.sock
  [ "$2" = few ] && pin="taskset -c 0-3" || pin=
  $pin "$X" --start-server >/dev/null 2>&1
  for p in $(pgrep -x sccache); do tr '\0' '\n' </proc/$p/environ 2>/dev/null | grep -qx "SCCACHE_SERVER_UDS=$SCCACHE_SERVER_UDS" && s=$p; done
  [ "$2" = few ] && taskset -a -c -p 0-1023 "$s" >/dev/null
  n=$(awk '/Threads/{print $2}' /proc/$s/status); l=$(cut -d' ' -f1 /proc/loadavg)
  a=$(date +%s.%N)
  /usr/bin/env bash -c 'TIMEFORMAT="%U %S"; time cargo build -q -j 6 --lib --manifest-path '"$T"'/rust/Cargo.toml -p l7r_gate_rustc >/dev/null 2>'"$W"'.err' 2>"$W.t"
  b=$(date +%s.%N); c=$(awk '{print $14+$15}' /proc/$s/stat)
  h=$("$X" --show-stats | awk '/^Cache hits  /{h=$3}/^Cache misses  /{m=$3}END{print h+0, m+0}')
  "$X" --stop-server >/dev/null 2>&1
  echo "$1 $2 threads=$n load=$l wall=$(echo "$a $b" | awk '{printf "%.1f",$2-$1}') cpu=$(awk '{printf "%.1f",$1+$2}' "$W.t") server_ticks=$c hits,misses=$h"
}
[ "$N" = 0 ] || one fill all "$W-cache"
i=0; while [ $i -lt "$N" ]; do i=$((i+1)); [ $((i%2)) = 1 ] && o="all few" || o="few all"; for f in $o; do one hits$i $f "$W-cache"; done; done
for f in ${MISSES:-all few few all}; do rm -rf "$W-cold"; one misses $f "$W-cold"; done
rm -rf "$W-tgt" "$W-cold" "$W-cache"
