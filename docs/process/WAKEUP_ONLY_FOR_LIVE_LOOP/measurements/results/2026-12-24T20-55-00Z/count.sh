#!/usr/bin/env bash
# The wakeup guard's firings in a window, by event and rule, and those that carry no session. Read-only.
# Usage: count.sh <since YYYY-MM-DD> <until YYYY-MM-DD, that day left out>, from the root of a project tree.
set -euo pipefail
rows() { make -s guard-log "$@" | grep -E '^[0-9]{4}-' || true; }
all=$(rows SINCE="$1" | awk -v u="$2" '$1 < u')
own=$(awk '$3 == "wakeup"' <<<"$all")
printf 'what\tcount\n'
printf 'first firing of any guard in the log read\t%s\n' "$(awk 'NR == 1 { print $1 }' <<<"$all")"
printf 'firings, every guard\t%s\n' "$(grep -c . <<<"$all" || true)"
printf 'firings, wakeup\t%s\n' "$(grep -c . <<<"$own" || true)"
awk 'NF { n[$4]++ } END { for (k in n) printf "of them, %s\t%d\n", k, n[k] }' <<<"$own" | sort
printf 'of them, naming no session\t%s\n' "$(awk '$2 == "unknown"' <<<"$own" | grep -c . || true)"
awk 'NF { n[substr($1, 1, 10)]++ } END { for (k in n) printf "of them, on %s\t%d\n", k, n[k] }' <<<"$own" | sort
