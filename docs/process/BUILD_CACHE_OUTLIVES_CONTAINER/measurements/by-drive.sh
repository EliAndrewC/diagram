#!/usr/bin/env bash
# by-drive.sh <from> <to> [builders]: the builds of a stretch (ISO UTC times) by the drive each wrote to, from the event logs' build lines.
# First a line a drive: its build lines, the red ones, its minutes and its trees. Then the same compile on both: a crate, kind, profile and
# unit that both drives built in the stretch, the middle of its seconds on each; and last the middle of the ratios, outside to laptop.
# Take <from> and <to> within one state of the laptop drive's 60 MB/s write limit (off 0 to 8 AM ET, and Sundays 10 AM to 2 PM; from
# 2027-01-04 also workdays 8 AM to 6 PM), and compare only like stretches.
# With `builders`, the green builds of the builders' own trees (b1, b2 ...) alone: the fairer reading, since the lane's and the coordinator's
# folders never move. The trees still do different work at different loads, so by-turns.sh is what settles whether a drive is slower.
# A torn line of a log is passed over: jq would else stop at it, and the stretch be cut short unseen.
set -euo pipefail
from=${1:?from, ISO UTC} to=${2:?to, ISO UTC}
who=${3:-}
events=${EVENTS:-$(git rev-parse --path-format=absolute --git-common-dir)/l7r-events}
rows=$(mktemp); trap 'rm -f "$rows"' EXIT
grep -h '"drive":' "$events"/*.jsonl | jq -Rc --arg a "$from" --arg b "$to" --arg w "$who" \
  'fromjson? | select(.ev == "Phase" and .drive != null and (.step | IN("build", "check", "cover-build", "lint", "tool-build")) and .t0[:19] >= $a[:19] and .t0[:19] < $b[:19] and ($w != "builders" or (.code == 0 and ((.clone // "") | test("/b[0-9]+$")))))' > "$rows" || true
jq -rs '
  def mid: sort | if length == 0 then null else .[length / 2 | floor] end;
  def at: sub("\\.[0-9]+Z$"; "Z") | fromdate;
  (group_by(.drive)[] | "\(.[0].drive)\t\(length) builds\t\(map(select(.code != 0)) | length) red\t\((map((.t1 | at) - (.t0 | at)) | add) / 60 | floor) min\t\(map(.clone | split("/") | last) | unique | join(" "))"),
  ([.[] | .drive as $d | .units[]? | select(.secs != null and .made != false) | {k: "\(.crate) \(.kind) \(.profile) \(.unit)", o: ($d != "laptop"), s: .secs}]
    | group_by(.k) | map({k: .[0].k, l: (map(select(.o | not).s) | mid), e: (map(select(.o).s) | mid), n: length}) | map(select(.l != null and .e != null and .l > 0))
    | (.[] | "\(.k)\tlaptop \(.l) s\toutside \(.e) s\tof \(.n)"), "same compiles on both: \(length), middle ratio outside to laptop: \(map(.e / .l) | mid)")
' "$rows"
