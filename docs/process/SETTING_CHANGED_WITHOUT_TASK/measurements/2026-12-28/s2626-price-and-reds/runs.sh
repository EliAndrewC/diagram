#!/bin/bash
# The figures of results.md beside this file: each past trial read again by price and by reds, and what a trial of each can show.
cd "$(git rev-parse --show-toplevel)" || exit 1
D=2026-12
t() { # name before after
  for f in all price reds; do
    m=2; [ $f = price ] && m=20%; [ $f = reds ] && m=5
    printf '%s | %s | ' "$1" "$f"
    make --no-print-directory how-sure MATTERS=$m FIGURE=$f BEFORE="$2" AFTER="$3" 2>/dev/null | awk -F' [|] ' '/^\| before/{b=$4" ("$2")"} /^\| after/{a=$4" ("$2")"} /^Difference/{split($0,d," \\(19"); r=d[1]} /^\*\*/{w=$0} /^IT MUST/{q=/AND DID/?" worse":" possibly worse"} END{print b" | "a" | "r" | "w q}'
  done
}
t "builders 8 to 12 evening" $D-26T00:28:00Z..$D-26T02:28:00Z $D-26T02:58:00Z..$D-26T04:50:00Z
t "builders by turns, 8 against 12" "$D-26T08:30:00Z..$D-26T10:00:00Z $D-26T12:30:00Z..$D-26T13:30:00Z" "$D-26T05:30:00Z..$D-26T08:00:00Z $D-26T10:30:00Z..$D-26T12:00:00Z"
t "places 8 to 10" $D-26T02:58:00Z..$D-26T04:59:00Z $D-26T05:30:00Z..$D-26T07:45:00Z
t "places 8 to 10, 12-23" $D-23T20:32:00Z..$D-24T00:22:00Z $D-24T00:22:00Z..$D-24T04:12:00Z
t "light 9 to 15" $D-24T23:17:00Z..$D-25T04:47:00Z $D-25T05:54:00Z..$D-25T11:24:00Z
t "research 9 to 1" $D-24T22:00:00Z..$D-25T01:41:00Z $D-25T01:41:00Z..$D-25T04:47:00Z
for f in price reds; do
  m=20%; [ $f = reds ] && m=5
  make --no-print-directory how-sure MATTERS=$m FIGURE=$f SCATTER=$D-21T18:00:00Z..$D-28T18:00:00Z | grep -E '^\| [0-9]|^To show'
done
