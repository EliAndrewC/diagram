#!/usr/bin/env bash
# count.sh <from> [<to>]: over the event logs, how often the git in memory was compiled truly (not served from the cache) and how often the suites that
# build on it ran, whole or in part.
cd "$(git -C /diagram rev-parse --path-format=absolute --git-common-dir)/l7r-events"
grep -h '"ev":"Phase"' ./*.jsonl | jq -Rrc --arg a "$1" --arg b "${2:-9}" '(fromjson? // empty) | select(.t0>=$a and .t0<$b) |
 if .step=="build" then (.units//[])[]|select(.crate=="l7r_held_git")|["held", .kind, (if .served then "served" else "compiled" end), .profile]|@tsv
 elif .step=="test" then .only as $o|(.crates//[])[]|["test", ., (if $o then "part" else "whole" end)]|@tsv else empty end' 
