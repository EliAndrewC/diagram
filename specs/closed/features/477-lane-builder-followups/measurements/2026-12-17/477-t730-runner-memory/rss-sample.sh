#!/bin/bash
# 477 T730: one line every 2 s for $1 seconds - utc, the lane runner's pid, VmRSS kB, VmHWM kB, its children (cmdline, cut).
end=$(( $(date +%s) + $1 ))
while [ "$(date +%s)" -lt "$end" ]; do
  for P in $(pgrep -f '^/home/agent/.cache/l7r-tools/good/l7r-gate lane --work /diagram/.git$'); do
    r=$(awk '/VmRSS/{print $2}' /proc/$P/status 2>/dev/null); h=$(awk '/VmHWM/{print $2}' /proc/$P/status 2>/dev/null)
    kids=$(for c in $(pgrep -P "$P"); do tr '\0' ' ' </proc/$c/cmdline 2>/dev/null | cut -c1-90; printf '|'; done | tr '\n' ' ')
    echo "$(date -u +%H:%M:%S) $P $r $h $kids"
  done
  sleep 2
done
