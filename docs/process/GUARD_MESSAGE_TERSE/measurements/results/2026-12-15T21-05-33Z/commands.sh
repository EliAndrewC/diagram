#!/bin/bash
# GUARD_MESSAGE_TERSE's measurement, from the repository root: the recorded wordings of docs/records/guard-messages.tsv by kind
# (count, longest, 90th percentile, past the budget, recorded with an OVER reason) against the budgets in
# rust/guard/src/suite_tools/messages.rs; then, of the last N commits on develop's history that change the record, those adding a
# row with an OVER reason (a wording ruled needed past its budget) and those adding a row past its kind's budget.
set -u
N=${N:-50}
R=${R:-develop}
T=docs/records/guard-messages.tsv
nb=$(grep -oE 'pub const NOTICE_BUDGET: usize = [0-9_]+' rust/guard/src/suite_tools/messages.rs | grep -oE '[0-9_]+$' | tr -d _)
rb=$(grep -oE 'pub const REFUSE_BUDGET: usize = [0-9_]+' rust/guard/src/suite_tools/messages.rs | grep -oE '[0-9_]+$' | tr -d _)
echo "budgets: notice $nb, refuse and block $rb characters"
for k in notice refuse block; do
  b=$rb; [ "$k" = notice ] && b=$nb
  awk -F'\t' -v k="$k" -v b="$b" 'NR>1 && $5==k {print $3, ($7!="")}' "$T" | sort -n | awk -v k="$k" -v b="$b" '
    {c[NR]=$1; n=NR; if ($1>b) over++; if ($2) why++}
    END {p=c[int(n*0.9+0.999)]; printf "%s: %d wordings, longest %d, p90 %d, past the budget %d, recorded with an OVER reason %d\n", k, n, c[n], p, over+0, why+0}'
done
echo "verdicts: $(awk -F'\t' 'NR>1{v[$2]++} END{for (x in v) printf "%s %d, ", x, v[x]}' "$T")"
commits=$(git log "$R" --format=%H -n "$N" -- "$T")
first=$(printf '%s\n' "$commits" | tail -1)
echo "window: the last $(printf '%s\n' "$commits" | grep -c .) commits on $R changing $T, since $(git show -s --format=%cI "$first")"
withover=0; past=0
for h in $commits; do
  added=$(git show --format= -U0 "$h" -- "$T" | grep -E '^\+[0-9a-f]{16}	')
  if printf '%s\n' "$added" | awk -F'\t' '$7!=""{f=1} END{exit !f}'; then withover=$((withover+1)); echo "OVER reason added: ${h:0:10}"; fi
  if printf '%s\n' "$added" | awk -F'\t' -v nb="$nb" -v rb="$rb" '{b=($5=="notice")?nb:rb; if ($3+0>b) f=1} END{exit !f}'; then past=$((past+1)); echo "row past its budget added: ${h:0:10}"; fi
done
echo "commits adding a row with an OVER reason: $withover"
echo "commits adding a row past its kind's budget: $past"
