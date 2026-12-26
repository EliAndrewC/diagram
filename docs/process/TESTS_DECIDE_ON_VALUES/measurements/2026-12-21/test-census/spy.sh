#!/usr/bin/env bash
# 491 T24: how many processes each test starts through PATH, by program: stand-ins for git, make, sh, bash, sleep and the project's
# other usual programs, each logging its name and passing its words on to the real one. libtest prints a test's name before it runs it
# alone (--test-threads=1), so a stand-in's line falls between two of its lines in one log. The run's times are not read. A program
# started by an absolute path is not seen. Rows: crate, test, git starts, sleep starts, other starts.
# Usage: [LEFT=<s>] spy.sh <tree> <target dir> <bins.tsv> <out dir>
set -uo pipefail
tree=$1; target=$2; bins=$3; out=$4; mkdir -p "$out/bin"; touch "$out/done.txt"; end=$((SECONDS + ${LEFT:-160}))
for p in git make sh bash sleep awk sed grep find jq cargo rustc node ps timeout flock env cp cat true; do
  real=$(command -v $p) || continue; case $real in /*) ;; *) real=/usr/bin/$p;; esac
  printf '#!/bin/dash\necho "SPY %s" >> "$SPY_LOG"\nexec %s "$@"\n' "$p" "$real" > "$out/bin/$p"; chmod +x "$out/bin/$p"
done
while IFS=$'\t' read -r c exe <&3; do
  b=$(basename "$exe"); grep -qx "$b" "$out/done.txt" && continue
  [ $SECONDS -lt $end ] || { echo "time up before $b"; exit 3; }
  dir=$tree/$c; pkg=$(sed -n 's/^name *= *"\(.*\)"/\1/p' "$dir/Cargo.toml" | head -1); tmp=$(mktemp -d /tmp/491-t24-tmp.XXXXXX); : > "$out/$b.log"
  ( cd "$dir" && env SPY_LOG="$out/$b.log" PATH="$out/bin:$HOME/.cargo/bin:$PATH" RUSTC_BOOTSTRAP=1 CARGO_TARGET_DIR="$target" CARGO="$HOME/.cargo/bin/cargo" \
      CARGO_MANIFEST_DIR="$dir" CARGO_PKG_NAME="$pkg" TMPDIR="$tmp" MAKELEVEL=1 MAKEFLAGS= \
      GIT_CONFIG_COUNT=1 GIT_CONFIG_KEY_0=core.fsync GIT_CONFIG_VALUE_0=none /usr/bin/timeout "${TMO:-900}" \
      "$exe" -Z unstable-options --format json --report-time --test-threads=1 ) < /dev/null >> "$out/$b.log" 2> "$out/$b.err"
  awk -v crate="$c" -v OFS='\t' '/^SPY git/{g++;next} /^SPY sleep/{s++;next} /^SPY /{o++;next}
    /"event": "started"/{ match($0,/"name": "[^"]*"/); t=substr($0,RSTART+9,RLENGTH-10); g=s=o=0; next}
    /"type": "test"/ && t!=""{print crate,t,g+0,s+0,o+0; t=""}' "$out/$b.log" >> "$out/spy.tsv"
  echo "$b" >> "$out/done.txt"; rm -rf "$tmp"
done 3< "$bins"
echo "all run"
