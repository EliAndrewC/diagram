#!/usr/bin/env bash
# 468 T15 replay: for each batch, export its snapshot, lint its red crates (all three gate passes), run
# `cargo clippy --fix` (machine-applicable only), lint again, and record before/after diagnostics as JSON.
# usage: replay.sh <batch> <snapshot> <crate dir>...
set -u
export PATH=$HOME/.cargo/bin:$PATH
SCR=${SCR:?set SCR to a scratch directory}
REPO=${REPO:-$(git rev-parse --show-toplevel)}
batch=$1; snap=$2; shift 2
T=$SCR/tree; OUT=$SCR/$batch; mkdir -p "$OUT"
export CARGO_TARGET_DIR=$SCR/target CARGO_BUILD_JOBS=6
rm -rf "$T"; mkdir -p "$T"
git -C "$REPO" archive "$snap" rust .cargo clippy.toml | tar -x -m -C "$T"
git -C "$T" init -q && git -C "$T" add -A && git -C "$T" -c user.name=r -c user.email=r@r commit -qm base
passes() { # crate dir
  echo "--all-targets"; echo "--all-targets --all-features"
  if awk '/^\[dev-dependencies\]/{d=1;next} /^\[/{d=0} d' "$T/$1/Cargo.toml" | grep -Eq 'path\s*=\s*"\."'; then echo "--lib"; fi
}
run_lint() { # tag crates...
  local tag=$1; shift
  : > "$OUT/$tag.json"
  for c in "$@"; do
    while read -r p; do
      (cd "$T" && cargo clippy --quiet $p --manifest-path "$c/Cargo.toml" --message-format=json -- -D warnings 2>>"$OUT/$tag.stderr") \
        | grep '"reason":"compiler-message"' >> "$OUT/$tag.json"
    done < <(passes "$c")
  done
}
start=$(date +%s)
run_lint before "$@"
t1=$(date +%s)
for c in "$@"; do
  while read -r p; do
    (cd "$T" && cargo clippy --quiet --fix --allow-dirty --allow-no-vcs $p --manifest-path "$c/Cargo.toml" 2>>"$OUT/fix.stderr")
  done < <(passes "$c")
done
t2=$(date +%s)
git -C "$T" diff > "$OUT/fix.diff"
git -C "$T" diff --stat > "$OUT/fix.stat"
run_lint after "$@"
t3=$(date +%s)
(cd "$T" && cargo fmt --all --check --manifest-path rust/Cargo.toml > "$OUT/fmt.out" 2>&1; echo "fmt-exit $?" >> "$OUT/fmt.out")
echo "lint_before_s=$((t1-start)) fix_s=$((t2-t1)) lint_after_s=$((t3-t2))" > "$OUT/times"
