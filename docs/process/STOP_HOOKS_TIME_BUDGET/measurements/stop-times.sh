#!/usr/bin/env bash
# From the guard log's timing rows: how long each event's guards took together, which guard passed a second, and how long a file lasts.
# Run: bash stop-times.sh [<the guard log's directory, ~/.claude/guard-log>]
set -euo pipefail
dir="${1:-$HOME/.claude/guard-log}"
files=("$dir"/stop-timing*.tsv)
echo -e "event\ttotals\tmedian_s\tp95_s\tover_1s\tshare_over"
for event in Stop SubagentStop UserPromptSubmit; do
  awk -F'\t' -v e="$event" '$2 == e && $3 == "(all)" {print $4}' "${files[@]}" | sort -n \
    | awk -v e="$event" '{v[NR] = $1; if ($1 >= 1) o++}
        END {if (NR) printf "%s\t%d\t%.3f\t%.3f\t%d\t%.3f\n", e, NR, v[int((NR + 1) / 2)], v[int(NR * 0.95 + 0.5)], o, o / NR}'
done
echo -e "\nevent\tguard at or past 1 s\trows\tseconds"
awk -F'\t' '$3 != "(all)" && $3 !~ /\// && $4 >= 1 {n[$2 "\t" $3]++; s[$2 "\t" $3] += $4}
  END {for (k in n) printf "%s\t%d\t%.0f\n", k, n[k], s[k]}' "${files[@]}" | sort -t$'\t' -k4,4nr | head -20
echo -e "\nfile\tbytes\tfirst row\tlast row"
for f in "${files[@]}"; do
  echo -e "$(basename "$f")\t$(stat -c %s "$f")\t$(head -1 "$f" | cut -f1)\t$(tail -1 "$f" | cut -f1)"
done
