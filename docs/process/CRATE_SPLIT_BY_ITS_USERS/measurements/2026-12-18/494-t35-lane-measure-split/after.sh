#!/usr/bin/env bash
# 494 T35: the figures after the split, two samples each, one pass at a time at -j 1; each edit follows a settled build of the same
# words, so no pass recompiles a dependency for a changed feature set. usage: after.sh <W> <the split tree>; <W>/src is moved aside first
W=$1; T=$2; R="$W/run.sh $W"; G=gate/crates
# .cargo too: it names the linker (rust-lld), and GNU ld's memory is the larger part of a small crate's test build
mkdir "$W/src" && tar -C "$T" --exclude=target -cf - .cargo rust Makefile docs/settings | tar -C "$W/src" -xmf - && [ -f "$W/src/.cargo/config.toml" ] || exit 1
P="lane_base lane_dispatch lane_watch lane_tier lane_batch lane_runner lane measure_lane measure_session measure"
p() { for c in $P; do printf -- '-p l7r_gate_%s ' "$c"; done; }
E="run:lane_batch:src/run.rs segment:lane:src/segment.rs yield:measure_session:src/measure/tool_yield.rs log:lane_base:src/log.rs"
$R after-warm test $(p) --no-run -j 1 || exit 1
for n in 1 2; do FRESH="$P" $R after-clean$n test $(p) --no-run -j 1 || exit 1; done
for x in $E; do
  IFS=: read -r name crate file <<< "$x"
  $R after-settle-$name test -p l7r_gate_$crate --no-run -j 1 || exit 1
  for n in 1 2; do EDIT=$G/$crate/$file $R after-edit-$name$n test -p l7r_gate_$crate --no-run -j 1 || exit 1; done
done
$R after-settle-bin build -p l7r_gate -j 1 || exit 1
for x in $E; do
  IFS=: read -r name crate file <<< "$x"
  for n in 1 2; do EDIT=$G/$crate/$file $R after-bin-$name$n build -p l7r_gate -j 1 || exit 1; done
done
echo AFTER-DONE >> "$W/runs.txt"
