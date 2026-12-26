#!/usr/bin/env bash
# <tmpdir> <out>: each pass, each suite dir's KB, one line `<t> <suite> <KB>`
T=$1; O=$2; : > "$O"
while :; do t=$(date +%s); for d in "$T"/l7r-hooks-suite-*; do [ -d "$d" ] || continue; k=$(du -sk "$d" 2>/dev/null | cut -f1); n=${d##*/l7r-hooks-suite-}; printf '%s %s %s\n' "$t" "${n%-p*}" "${k:-0}" >> "$O"; done; timeout 1 tail -f /dev/null; done
