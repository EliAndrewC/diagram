#!/usr/bin/env bash
# 491 T02 (477 T624's script, unchanged): one hook suite run under xtrace, each trace line stamped with the time and its outermost function, so each case's
# seconds are the sum of the gaps between the lines inside it. Usage: suite-cases.sh <suite file> <out prefix>
suite=$1; out=$2; tree=/diagram/.worktrees/b3
mkdir -p "$out.tmp"; t0=${EPOCHREALTIME/,/.}
( cd "$tree" && PARTS_MAX=1 TMPDIR="$out.tmp" BASH_XTRACEFD=9 PS4='+${EPOCHREALTIME}|${FUNCNAME[*]}|${LINENO}|${BASH_LINENO[*]}| ' timeout "${TMO:-600}" bash -x "$suite" ) < /dev/null > "$out.out" 2> "$out.err" 9> "$out.trace"
rc=$?; t1=${EPOCHREALTIME/,/.}; rm -rf "$out.tmp"
echo "rc $rc wall $(echo "$t1 - $t0" | bc)" > "$out.wall"
# a line's gap is charged to the outermost function of the line before it (the last word before `main`, or main itself)
grep -a '^+*[0-9]*\.[0-9]*|' "$out.trace" | sed 's/^+*//' | awk -F'|' '{
  n=split($2, f, " "); fn = (n>=2) ? f[n-1] : "main"; for (i=1;i<=n;i++) if (f[i] ~ /^case/) fn=f[i]; if (fn !~ /^case/) { split($4, bl, " "); fn = (n>=2) ? "main:" bl[n-1] : "main:" $3 }
  if (prev != "") s[pf] += $1 - prev; prev=$1; pf=fn } END { for (k in s) printf "%.3f\t%s\n", s[k], k }' | sort -rn > "$out.cases"
