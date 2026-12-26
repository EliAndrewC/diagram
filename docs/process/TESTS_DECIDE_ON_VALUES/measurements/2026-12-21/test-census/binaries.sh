#!/usr/bin/env bash
# 491 T24: each workspace crate's current test binaries, one row each: crate dir, binary path. Read from cargo's own fingerprints
# (a `test-*` file in .fingerprint/<package>-<hash>/ marks a test build), the newest build of each package and target.
# Usage: binaries.sh <tree> <target dir>/debug
tree=$1; dbg=$2
while read -r d; do
  pkg=$(sed -n 's/^name *= *"\(.*\)"/\1/p' "$tree/$d/Cargo.toml" | head -1)
  for f in "$dbg"/.fingerprint/"$pkg"-*/test-*; do
    case $f in *.json|*\**) continue;; esac
    h=$(basename "$(dirname "$f")"); h=${h##*-}; k=$(basename "$f")
    [ "${h//[0-9a-f]/}" = "" ] && [ "${#h}" = 16 ] || continue
    for e in "$dbg"/deps/*-"$h"; do [ -x "$e" ] && printf '%s\t%s\t%s\t%s\n' "$(stat -c %Y "$e")" "$d" "$k" "$e"; done
  done
done < <(cd "$tree" && git ls-files 'rust/*Cargo.toml' | sed 's|/Cargo.toml||' | grep -v '^rust$') | sort -rn | awk -F'\t' '!s[$2,$3]++ {print $2 "\t" $4}' | sort
