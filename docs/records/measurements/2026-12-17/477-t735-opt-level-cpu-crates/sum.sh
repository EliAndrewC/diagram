#!/usr/bin/env bash
# 477 T735: results.tsv summed - each config's and crate's parallel runs (run-b..g; run-a, HEAD's first, rebuilt checks and is left
# out) as median wall and median user+sys CPU s, the serial run (ser-b, plus HEAD's ser-a), the edits (edit-a..c) summed by kind.
f=${1:-$(dirname "$0")/results.tsv}
med() { sort -n | awk '{x[NR]=$1} END {if (NR) printf "%.1f", (NR%2 ? x[(NR+1)/2] : (x[NR/2]+x[NR/2+1])/2); else printf "-"}'; }
printf 'config\tcrate\trun wall med\trun user med\trun user+sys med\tser wall\tser user+sys\n'
for c in head o0 o1 o2 s2; do for k in l7r_shared l7r_guard l7r_gate_checks; do
  rows=$(awk -F'\t' -v c=$c -v k=$k '$1==c && $2 ~ "^run-[b-g]-"k"$"' "$f")
  w=$(cut -f3 <<<"$rows" | med); u=$(cut -f4 <<<"$rows" | med); us=$(awk -F'\t' '{print $4+$5}' <<<"$rows" | med)
  s=$(awk -F'\t' -v c=$c -v k=$k '$1==c && $2 ~ "^ser-[ab]-"k"$" {printf "%s%.0f", (n++?"/":""), $3}' "$f")
  ss=$(awk -F'\t' -v c=$c -v k=$k '$1==c && $2 ~ "^ser-[ab]-"k"$" {printf "%s%.0f", (n++?"/":""), $4+$5}' "$f")
  printf '%s\t%s\t%s\t%s\t%s\t%s\t%s\n' $c $k "$w" "$u" "$us" "$s" "$ss"
done; done
printf '\nconfig\tedit\twall a/b/c\tuser+sys a/b/c\n'
for c in head o0 o1 o2 s2; do for e in shared-l7r_shared shared-l7r_guard shared-l7r_gate_checks guard checks; do
  awk -F'\t' -v c=$c -v e=$e '$1==c && $2 ~ "^edit-[abc]-"e"$" {w=w (w?"/":"") sprintf("%.0f",$3); u=u (u?"/":"") sprintf("%.0f",$4+$5)} END {printf "%s\t%s\t%s\t%s\n", c, e, w, u}' "$f"
done; done
printf '\nconfig\tclean build (nr + warm) wall s\tuser+sys s\n'
for c in head o0 o1 o2 s2; do awk -F'\t' -v c=$c '$1==c && ($2=="nr" || $2 ~ /^warm-/) {w+=$3; u+=$4+$5} END {printf "%s\t%.0f\t%.0f\n", c, w, u}' "$f"; done
