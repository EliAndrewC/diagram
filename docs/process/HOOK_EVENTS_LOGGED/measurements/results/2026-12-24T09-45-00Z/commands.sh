#!/bin/sh
# DAY=<YYYY-MM-DD> sh commands.sh - the hook events' lines of one UTC day over every log: the event, whether only the fallback named the
# line's feature, and whether it carries `writes`, each combination counted.
cd "$(git rev-parse --git-common-dir)/l7r-events" || exit 1
for f in ./*.jsonl; do
  [ "$(date -u -r "$f" +%F)" \< "$DAY" ] || LC_ALL=C grep -a "^{\"t\":\"$DAY" "$f"
done | LC_ALL=C grep -av '"ev":"\(Phase\|BgEnd\)"' | LC_ALL=C awk '
  { ev = "none"; if (match($0, /"ev":"[A-Za-z]*"/)) ev = substr($0, RSTART + 6, RLENGTH - 7)
    fb = index($0, "\"fallback\":true") ? "fallback" : "named"; w = index($0, "\"writes\":[") ? "writes" : "-"
    n[ev "\t" fb "\t" w]++ }
  END { print "event\tfeature\twrites\tlines"; for (k in n) print k "\t" n[k] }' | sort
# run as: DAY=2026-12-23 sh commands.sh > counts.tsv
# and beside it: make guard-log GUARD=event-log SINCE=2026-11-23 (no matching firings)
