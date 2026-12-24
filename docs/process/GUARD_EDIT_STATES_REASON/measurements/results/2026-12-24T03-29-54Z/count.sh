#!/usr/bin/env bash
# The guard-file guard's firings by event and rule, and what came before each no-marker refusal. Read-only.
# Usage: count.sh <since YYYY-MM-DD> <until YYYY-MM-DD, that day left out>, from the root of a project tree.
set -euo pipefail
rows=$(make -s guard-log GUARD=guard-file SINCE="$1" | grep -E '^[0-9]{4}-' | awk -v u="$2" '$1 < u')
printf 'event\tcount\n'
awk '{ n[$4]++ } END { for (k in n) printf "%s\t%d\n", k, n[k] }' <<<"$rows" | sort
# a no-marker refusal whose path (the row's last field) had a Read reminder in the 24 hours before it, and one followed by an escape
# of the same path within the hour
awk '{ split($1, a, /[-T:]/); t = mktime(a[1] " " a[2] " " a[3] " " a[4] " " a[5] " " a[6]); p = $NF
       if ($4 ~ /^reminded/) told[p] = t
       if ($4 == "blocked/no-marker") { b++; if (p in told && t - told[p] <= 86400) after++; open[p] = t; next }
       if ($4 ~ /^escaped/ && p in open) { if (t - open[p] <= 3600) again++; delete open[p] } }
     END { printf "no-marker refusals\t%d\nthe path was read with a reminder in the 24 h before\t%d\nthe path then edited with a reason within the hour (once a run of refusals)\t%d\n", b, after, again }' <<<"$rows"
printf 'tasks named by the subjects of the commits on develop in the window\t%s\n' \
  "$(git log develop --since="$1T00:00:00Z" --until="$2T00:00:00Z" --format=%s | grep -oE '\b[0-9]{3} T[0-9]+' | sort -u | wc -l)"
