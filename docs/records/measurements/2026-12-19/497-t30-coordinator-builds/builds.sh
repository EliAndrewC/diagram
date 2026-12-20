#!/usr/bin/env bash
# builds.sh <events dir> <coordinator's tree> <from, UTC ISO>: the tool builds and slot waits of the coordinator's tree, by make target
# (497 T30). `grep -a`: one feature's log holds a NUL byte, and without it grep drops the rest of that file.
set -uo pipefail
find "$1" -maxdepth 1 -name '*.jsonl' -print0 | LC_ALL=C nice -n 10 xargs -0 grep -ahE "\"step\":\"(tool-build|slot-wait)\".*\"clone\":\"$2\"" | jq -nRr --arg s "$3" '
 def ts: (.[0:19]+"Z"|fromdate) + ((.[20:23]|tonumber? // 0)/1000);
 def r: (map(.w)|sort) as $w | [length, ($w|add|round), ($w[(length/2|floor)]|round), ($w|max|round), (map(select(.w>=60))|length)];
 [inputs | fromjson?] | unique | map(select(.t0>=$s) | .w=((.t1|ts)-(.t0|ts)) | .make=(if (.make//"")=="" then "(none)" else .make end)) |
 ("step name make | n total_s median_s max_s n>=60s",
  ([group_by([.step,.name,.make])[] | {k:[.[0].step,.[0].name,.[0].make],v:r}] | sort_by(-.v[1])[] | (.k+.v|map(tostring)|join("  "))),
  "every l7r-gate build: \(map(select(.step=="tool-build" and .name=="l7r-gate"))|r|tostring)")'
