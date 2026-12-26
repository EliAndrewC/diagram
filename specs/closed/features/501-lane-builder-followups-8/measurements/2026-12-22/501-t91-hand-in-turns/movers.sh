#!/usr/bin/env bash
# movers.sh <from> <to>: staging's first-parent moves, by whether they touch specs/ alone, docs or code
git log --first-parent --since="$1" --until="$2" --format=%H refs/heads/staging | while read -r c; do
  p=$(git diff --name-only "$c^1" "$c")
  s=$(git log -1 --format=%s "$c")
  k=other; [[ $s =~ ^[0-9]{3}\ T[0-9]+ ]] && k=task; [[ $s =~ ^file-staged|filed\ from|^arbiter ]] && k=filing
  if [ -z "$(grep -v '^specs/' <<<"$p")" ]; then w=specs; elif [ -z "$(grep -vE '^(specs|docs)/' <<<"$p")" ]; then w=docs; else w=code; fi
  echo "$k $w"
done | sort | uniq -c | sort -rn
