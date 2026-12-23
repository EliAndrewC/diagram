#!/usr/bin/env bash
# 477 T289: the builder pre-review trial's five figures (candidate ident BUILDER_PRE_REVIEW), read-only, over two windows:
#   W7  - the HOURS (168) before UNTIL;
#   N60 - the last N (60) changes landed on main before UNTIL.
# The figures: (1) follow-up tasks filed per landed change (builder-filed boxes + tier-review findings carried as tasks),
# (2) tier-review findings per change, (3) landing throughput - changes reaching main per hour (468 T165's metric),
# (4) builder wall minutes per task and (5) builder tokens per task.
# Rerun unchanged at a check-in: UNTIL=<ISO UTC> [HOURS=168] [N=60] [OUT=<dir>] bash baseline.sh  (from any tree of the repo).
# Sources: <git common dir>/l7r-lane/lane.jsonl (landed events), l7r-lane/findings.jsonl (finding, reviewed, deferred),
# git (each landed change's message and its tasks.md diff), the agent transcripts under ~/.claude/projects/-diagram*/ (a builder
# is a transcript whose first user prompt carries a `BUILDER-BRIEF <feature> T<n> KIND=<kind>` line), and `l7r-gate measure
# spent` (make spent's fold) for each builder transcript's tokens.
set -euo pipefail
UNTIL=${UNTIL:-2026-12-09T13:30:00Z}
HOURS=${HOURS:-168}
N=${N:-60}
SINCE=$(date -u -d "$UNTIL $HOURS hours ago" +%FT%TZ)
TOP=$(git rev-parse --show-toplevel)
GC=$(cd "$TOP" && cd "$(git rev-parse --git-common-dir)" && pwd)
LANE=$GC/l7r-lane
OUT=${OUT:-$(mktemp -d)}
mkdir -p "$OUT"
echo "window W7: $SINCE .. $UNTIL ($HOURS h); N60: the last $N changes landed before $UNTIL; tables in $OUT"

# --- landed changes: utc, batch, sha (one row a change, in landing order) ---
jq -r --arg u "$UNTIL" 'select(.event=="landed" and .utc<$u) | .utc as $t | .batch as $b | .landed[] | [$t,$b,.]|@tsv' \
  "$LANE/lane.jsonl" > "$OUT/landed-all.tsv"
awk -F'\t' -v s="$SINCE" '$1>=s' "$OUT/landed-all.tsv" > "$OUT/landed-w7.tsv"
tail -n "$N" "$OUT/landed-all.tsv" > "$OUT/landed-n60.tsv"

# --- per change: feature, tasks, builder-filed boxes (new `- [ ] T<n>` lines in specs/*/tasks.md), findings, carried ---
jq -r 'select(.event=="finding") | [.id,.commit,.class,.utc]|@tsv' "$LANE/findings.jsonl" > "$OUT/findings.tsv"
jq -r 'select(.event=="deferred") | [.id,.task,.utc]|@tsv' "$LANE/findings.jsonl" > "$OUT/deferred.tsv"
per_change() {
  while IFS=$'\t' read -r t b c; do
    subj=$(git -C "$TOP" log -1 --format=%s "$c")
    ft=$(printf '%s' "$subj" | grep -oE '^[0-9]{3} T[0-9]+([,-]T?[0-9]+)*' || true)
    # a subject naming its task in parentheses at its end, `... (470 T107)`
    [ -n "$ft" ] || ft=$(printf '%s' "$subj" | grep -oE '\([0-9]{3} T[0-9]+([,-]T?[0-9]+)*' | tail -1 | tr -d '(' || true)
    filed=$(git -C "$TOP" show --format= -U0 "$c" -- 'specs/*/tasks.md' | grep -cE '^\+- \[ \] T[0-9]+' || true)
    fnd=$(awk -F'\t' -v c="$c" '$2==c' "$OUT/findings.tsv" | wc -l)
    car=$(awk -F'\t' -v c="$c" 'NR==FNR{if($2==c)id[$1]=1;next} ($1 in id)' "$OUT/findings.tsv" "$OUT/deferred.tsv" | wc -l)
    printf '%s\t%s\t%s\t%s\t%s\t%s\t%s\n' "$t" "$b" "${c:0:10}" "${ft:-none}" "$filed" "$fnd" "$car"
  done
}
per_change < "$OUT/landed-w7.tsv" > "$OUT/changes-w7.tsv"
per_change < "$OUT/landed-n60.tsv" > "$OUT/changes-n60.tsv"

stats() { # column of numbers on stdin -> n, sum, mean, median, p90
  sort -n | awk '{v[NR]=$1; s+=$1} END{if(NR==0){print "n=0";exit}
    m=(NR%2)?v[(NR+1)/2]:(v[NR/2]+v[NR/2+1])/2; p=v[int(0.9*NR+0.999)];
    printf "n=%d sum=%.0f mean=%.2f median=%.1f p90=%.1f\n", NR, s, s/NR, m, p}'
}
span_h() { # hours from the first to the last utc of column 1
  awk -F'\t' 'NR==1{a=$1} {z=$1} END{print a"\t"z}' "$1" | while IFS=$'\t' read -r a z; do
    echo "scale=2; ($(date -u -d "$z" +%s) - $(date -u -d "$a" +%s)) / 3600" | bc; done
}

for w in w7 n60; do
  f=$OUT/changes-$w.tsv
  echo
  echo "== $w: $(wc -l < "$f") changes landed"
  echo "(1) follow-ups filed per landed change:"
  echo "    builder-filed boxes, all changes:        $(cut -f5 "$f" | stats)"
  echo "    builder-filed boxes, changes adding <=10: $(awk -F'\t' '$5<=10{print $5}' "$f" | stats)  (over 10: $(awk -F'\t' '$5>10{printf "%s %s=%s; ", $3,$4,$5}' "$f"))"
  echo "    carried findings (deferred to a task):   $(cut -f7 "$f" | stats)"
  echo "    both, per change:                        $(awk -F'\t' '{print $5+$7}' "$f" | stats)"
  echo "(2) tier-review findings per landed change: $(cut -f6 "$f" | stats)"
done

# (2) also per reviewed change over W7 (every change a batch review read, landed or not), by class
echo
jq -r --arg s "$SINCE" --arg u "$UNTIL" 'select(.event=="reviewed" and .utc>=$s and .utc<$u) | .changes[]' "$LANE/findings.jsonl" | sort -u > "$OUT/reviewed-w7.txt"
nrev=$(wc -l < "$OUT/reviewed-w7.txt")
nbat=$(jq -r --arg s "$SINCE" --arg u "$UNTIL" 'select(.event=="reviewed" and .utc>=$s and .utc<$u) | .batch' "$LANE/findings.jsonl" | wc -l)
nf=$(awk -F'\t' -v s="$SINCE" -v u="$UNTIL" '$4>=s && $4<u' "$OUT/findings.tsv" | wc -l)
ncar=$(awk -F'\t' -v s="$SINCE" -v u="$UNTIL" '$3>=s && $3<u' "$OUT/deferred.tsv" | wc -l)
echo "== w7 reviews: $nbat batch reviews over $nrev distinct changes; $nf findings ($(echo "scale=3; $nf/$nrev" | bc) a reviewed change), $ncar carried as tasks"
echo "   by class: $(awk -F'\t' -v s="$SINCE" -v u="$UNTIL" '$4>=s && $4<u{c[$3]++} END{for(k in c) printf "%s %d; ", k, c[k]}' "$OUT/findings.tsv")"
echo "   a dependent had to change / the wrong case had occurred (review-tier's falsifier, docs/process/audits/review-tier.md): $(jq -r --arg s "$SINCE" --arg u "$UNTIL" 'select(.event=="finding" and .utc>=$s and .utc<$u) | [.dependent,.occurred]|@tsv' "$LANE/findings.jsonl" | awk '{n++; if($1=="true")d++; if($2=="true")o++} END{printf "dependent %d of %d, occurred %d of %d", d, n, o, n}')"

# (3) throughput
echo
echo "(3) throughput: w7 $(wc -l < "$OUT/landed-w7.tsv") changes / $HOURS h = $(echo "scale=2; $(wc -l < "$OUT/landed-w7.tsv")/$HOURS" | bc) an hour"
nb=$(jq -r --arg s "$SINCE" --arg u "$UNTIL" 'select(.event=="landed" and .utc>=$s and .utc<$u) | (.landed|length)' "$LANE/lane.jsonl" | awk '{n++; if($1==0)z++} END{print n" batches, "z" landed nothing"}')
echo "    w7 lane batches: $nb"
h=$(span_h "$OUT/landed-n60.tsv")
echo "    n60: $N changes landed $(head -1 "$OUT/landed-n60.tsv" | cut -f1) .. $(tail -1 "$OUT/landed-n60.tsv" | cut -f1), $h h = $(echo "scale=2; ($N-1)/$h" | bc) an hour (N-1 over the span from the first to the last landing)"

# (4), (5) builders: one row a builder transcript whose first prompt carries a BUILDER-BRIEF <feature> T<n> line
FIRST='def txt: if type=="string" then . elif type=="array" then (map(select(type=="object" and .type=="text") | .text) | join("")) else "" end;
first(inputs | select(.type=="user")) as $u | ($u.message.content | txt) as $p
| ($p | capture("(?m)^BUILDER-BRIEF (?<f>\\S+) (?<t>T[0-9][^ ]*) KIND=(?<k>\\S+)")?) as $b | select($b != null)
| [input_filename, $b.f, $b.t, $b.k]|@tsv'
find "$HOME"/.claude/projects -maxdepth 4 -path "$HOME/.claude/projects/-diagram*" -name '*.jsonl' -newermt "$SINCE" -print0 \
  | xargs -0 grep -l 'BUILDER-BRIEF' 2>/dev/null | while read -r p; do jq -nr "$FIRST" "$p" 2>/dev/null || true; done > "$OUT/builders-cand.tsv"
while IFS=$'\t' read -r p f t k; do
  se=$(jq -r '.timestamp // empty' "$p" | sort | sed -n '1p;$p' | tr '\n' '\t')
  a=${se%%$'\t'*}; z=$(printf '%s' "$se" | cut -f2)
  [[ -z "$a" || "$a" < "$SINCE" || ! "$a" < "$UNTIL" ]] && continue
  min=$(echo "scale=1; ($(date -u -d "$z" +%s) - $(date -u -d "$a" +%s)) / 60" | bc)
  tok=$("$TOP/scripts/gates/l7r-gate.sh" measure spent "$p" | jq -r '[.total,.fresh,.cache_read,.output]|@tsv')
  printf '%s\t%s\t%s\t%s\t%s\t%s\t%s\n' "$a" "$f" "$t" "$k" "$min" "$tok" "$p"
done < "$OUT/builders-cand.tsv" > "$OUT/builders-w7.tsv"
# per task: a task's builders summed (a fix's handoff, a build half and its closing half); fix-up builders apart, a batch's not a task's
awk -F'\t' '$4!="fixup"{k=$2" "$3; m[k]+=$5; tk[k]+=$6; n[k]++} END{for(k in m) printf "%s\t%.1f\t%d\t%d\n", k, m[k], tk[k], n[k]}' \
  "$OUT/builders-w7.tsv" | sort > "$OUT/tasks-w7.tsv"
echo
echo "(4)(5) builders started in w7: $(wc -l < "$OUT/builders-w7.tsv") transcripts; by kind: $(cut -f4 "$OUT/builders-w7.tsv" | sort | uniq -c | awk '{printf "%s %s; ", $2, $1}')"
for k in fix measurement build-half closing-half fixup; do
  awk -F'\t' -v k="$k" '$4==k' "$OUT/builders-w7.tsv" > "$OUT/.k"
  [ -s "$OUT/.k" ] || continue
  echo "    $k wall min: $(cut -f5 "$OUT/.k" | stats)"
  echo "    $k tokens:   $(cut -f6 "$OUT/.k" | stats)"
done
echo "    per task (non-fixup builders summed, $(wc -l < "$OUT/tasks-w7.tsv") tasks):"
echo "      wall min: $(cut -f2 "$OUT/tasks-w7.tsv" | stats)"
echo "      tokens:   $(cut -f3 "$OUT/tasks-w7.tsv" | stats)"
# n60: the builders of the tasks the last N landed changes name (a change's subject's feature and tasks)
awk -F'\t' '$4!="none"{print $4}' "$OUT/changes-n60.tsv" | while read -r f ts; do
  for t in $(printf '%s' "$ts" | tr ',' ' '); do printf '%s %s\n' "$f" "T${t#T}"; done
done | sort -u > "$OUT/n60-tasks.txt"
awk -F'\t' 'NR==FNR{want[$0]=1;next} {split($1,a," "); f=a[1]; split(a[2],ts,","); for(i in ts){x=ts[i]; sub(/^T?/,"T",x); if((f" "x) in want){print; break}}}' \
  "$OUT/n60-tasks.txt" "$OUT/tasks-w7.tsv" > "$OUT/tasks-n60.tsv"
echo "    n60: $(wc -l < "$OUT/n60-tasks.txt") tasks named by the $N changes, $(wc -l < "$OUT/tasks-n60.tsv") with a builder started in w7"
echo "      wall min: $(cut -f2 "$OUT/tasks-n60.tsv" | stats)"
echo "      tokens:   $(cut -f3 "$OUT/tasks-n60.tsv" | stats)"
