#!/usr/bin/env bash
# count.sh - the guard log's entries, live and archived, as the tables of counts.tsv. Read-only; run from anywhere.
L=~/.claude/guard-log
rows=$(mktemp)
{ for f in "$L"/archive/*.tar.gz; do tar -xzOf "$f"; done; find "$L" -maxdepth 1 -name '2026*.json' -print0 | xargs -0 cat; } |
  jq -r '[.utc[0:10], .guard, .event, .rule, (.session == "unknown"), (.detail == "")] | @tsv' > "$rows"
printf 'table\tkey\tcount\n'
awk -F'\t' '{print "all\tentries"} $5=="true"{print "all\tsession unknown"} $6=="true"{print "all\tempty detail"} $3==$4{print "all\trule is the event"}' "$rows" | sort | uniq -c | awk '{n=$1; $1=""; sub(/^ /,""); sub(/ /,"\t"); print $0 "\t" n}'
cut -f2 "$rows" | sort -u | awk 'END{print "all\tguards\t" NR}'
cut -f2,4 "$rows" | sort -u | awk 'END{print "all\tguard and rule pairs\t" NR}'
cut -f3 "$rows" | sort | uniq -c | sort -rn | awk '{print "event\t" $2 "\t" $1}'
awk -F'\t' '$3=="blocked"{b[$2]++; g[$2]} $3=="escaped"{e[$2]++; g[$2]} END{for (k in g) if (b[k]+e[k] >= 100) printf "escape rate\t%s\t%d of %d (%.0f%%)\n", k, e[k], e[k]+b[k], 100*e[k]/(e[k]+b[k])}' "$rows" | sort -t"$(printf '\t')" -k2
rm -f "$rows"
