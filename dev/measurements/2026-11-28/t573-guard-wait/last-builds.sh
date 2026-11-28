#!/usr/bin/env bash
# T573: each tree's LAST guard build, from two mtimes: guard.started (the build's start) and the linked binary in tool/ (its end)
for d in "$HOME"/.cache/l7r-cargo-target/*/; do
  s=$d/guard.started; b=$d/tool/l7r-guar; b=${b}d
  [ -e "$s" ] && [ -e "$b" ] || continue
  awk -v n="$(basename "$d")" -v a="$(stat -c %.Y "$s")" -v e="$(stat -c %.Y "$b")" -v w="$(date -u -d "@$(stat -c %Y "$s")" +%m-%dT%H:%MZ)" 'BEGIN{printf "%s\t%s\t%.1f\n", n, w, e-a}'
done
