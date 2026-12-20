#!/usr/bin/env bash
# Each hold of the lane's log, its minutes to its release, its reason; then each owed line a stale hold drew. Run at the tree's top.
set -u
printf 'placed\tminutes\twhat\n'
jq -Rrn 'foreach (inputs | fromjson? | select(.event == "hold" or .event == "release" or (.event == "owed" and .why == "hold"))) as $r
  ({}; if $r.event == "hold" then {placed: $r} elif $r.event == "release" then {was: .placed, end: $r} else {placed: .placed, wake: $r} end;
  if .wake then [.wake.utc, "-", "WAKE " + (.wake.line | split(") and ") | last | .[0:110])]
  elif .was then [.was.utc, (((.end.utc | fromdate) - (.was.utc | fromdate)) / 60 * 10 | round / 10 | tostring), .was.reason[0:90]]
  else empty end | join("\t"))' "$(git rev-parse --git-common-dir)/l7r-lane/lane.jsonl"
