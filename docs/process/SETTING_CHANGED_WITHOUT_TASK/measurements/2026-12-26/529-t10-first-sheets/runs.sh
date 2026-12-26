#!/bin/bash
# The figures of results.md beside this file: each past trial read again, what a trial can show, the scatter from hour to hour.
cd "$(git rev-parse --show-toplevel)"
D=2026-12
t() { # name counts before after
  for f in all compiled documentation minutes; do
    m=2; [ $f = minutes ] && m=20%
    printf '%s | %s | ' "$1" "$f"
    timeout 160 make --no-print-directory how-sure MATTERS=$m FIGURE=$f COUNTS="$2" BEFORE="$3" AFTER="$4" 2>&1 | awk -F' [|] ' '/^\| before/{b=$4" ("$2")"} /^\| after/{a=$4" ("$2")"} /^Difference/{split($0,d," \\(19"); r=d[1]} /^\*\*/{w=$0} /SQUEEZE/{q=" "$1" "$2" "$3; sub(/ of$/,"",q)} END{print b" | "a" | "r" | "w q}'
  done
}
t "builders 8 to 12 evening" "8 12" $D-26T00:28:00Z..$D-26T02:28:00Z $D-26T02:58:00Z..$D-26T04:50:00Z
t "builders by turns, 8 against 12" "8 12" "$D-26T08:30:00Z..$D-26T10:00:00Z $D-26T12:30:00Z..$D-26T13:30:00Z" "$D-26T05:30:00Z..$D-26T08:00:00Z $D-26T10:30:00Z..$D-26T12:00:00Z"
t "places 8 to 10" "8 10" $D-26T02:58:00Z..$D-26T04:59:00Z $D-26T05:30:00Z..$D-26T07:45:00Z
t "places 8 to 10, 12-23" "8 10" $D-23T20:32:00Z..$D-24T00:22:00Z $D-24T00:22:00Z..$D-24T04:12:00Z
t "light 9 to 15" "9 15" $D-24T23:17:00Z..$D-25T04:47:00Z $D-25T05:54:00Z..$D-25T11:24:00Z
t "research 9 to 1" "9 1" $D-24T22:00:00Z..$D-25T01:41:00Z $D-25T01:41:00Z..$D-25T04:47:00Z
for f in all compiled documentation minutes; do make --no-print-directory how-sure MATTERS=20% FIGURE=$f SCATTER=$D-19T13:50:00Z..$D-26T13:50:00Z | grep -E '^\| [0-9]|^To show'; done
make --no-print-directory tasks-landed SINCE=2026-12-25T13:50:00Z UNTIL=2026-12-26T13:50:00Z
