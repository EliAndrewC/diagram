#!/usr/bin/env bash
# The sync's step log read, read-only: steps.sh <log> [<since, YYYY-MM-DD>] - each step's runs, median, ninetieth percentile and
# longest, a hook's and a hand's apart; a hook run's other steps summed, the room its bounds must leave; then each lock wait at its
# bound or past it (5 s a hook's, 30 s a hand's) and each fetch of 10 s or more.
log=$1 since=${2:-0000}
echo "from $(awk -v s="$since" '$1 >= s {print $1; exit}' "$log") to $(tail -1 "$log" | cut -d' ' -f1)"
for who in hook hand; do
  for step in fetch mirror; do
    awk -v s="$since" -v w="$who" -v t="step=$step" '$1 >= s && $4 == w && $5 == t && $6 != "start" {sub("s$", "", $6); print $6}' "$log" \
      | sort -n | awk -v w="$who" -v t="$step" '{a[NR] = $1} END {if (NR) printf "%s %s: %d runs, median %s s, p90 %s s, longest %s s\n", w, t, NR, a[int((NR + 1) / 2)], a[int(NR * 0.9 + 0.5)], a[NR]; else printf "%s %s: 0 runs\n", w, t}'
  done
done
awk -v s="$since" '$1 >= s && $4 == "hook" {k = $2 " " $3; v = $6; sub("s$", "", v)
  if ($5 == "end") {if (k in sum) print sum[k]; delete sum[k]} else if ($6 != "start" && $5 != "step=fetch" && $5 != "step=mirror") sum[k] += v}' "$log" \
  | sort -n | awk '{a[NR] = $1; if ($1 > 10) over++} END {if (NR) printf "hook, the other steps summed a run: %d ended runs, median %s s, p90 %s s, longest %s s, past 10 s %d\n", NR, a[int((NR + 1) / 2)], a[int(NR * 0.9 + 0.5)], a[NR], over; else print "hook, the other steps: 0 ended runs"}'
echo "at or past a bound:"
awk -v s="$since" '$1 >= s && $6 != "start" {v = $6; sub("s$", "", v); if (($5 == "step=mirror" && v + 0 >= ($4 == "hook" ? 5 : 30)) || ($5 == "step=fetch" && v + 0 >= 10)) print $1, $4, $5, $6}' "$log"
