#!/bin/bash
# S844: one line every 2 s for $1 s - utc, the runner's pid, VmRSS kB, VmHWM kB, its image, the largest rustc's VmRSS and VmHWM kB
end=$(( $(date +%s) + $1 ))
while [ "$(date +%s)" -lt "$end" ]; do
  for P in $(pgrep -f '^/home/agent/.cache/l7r-tools/good/l7r-gate lane --work( --tier check)? /diagram/.git$'); do
    r=$(awk '/VmRSS/{print $2}' /proc/$P/status 2>/dev/null); h=$(awk '/VmHWM/{print $2}' /proc/$P/status 2>/dev/null)
    img=$(readlink /proc/$P/exe | sed 's/.*good\.\(.\{10\}\).*/\1/')
    m=$(for c in $(pgrep -x rustc); do awk '/VmHWM/{h=$2}/VmRSS/{r=$2}END{if(h)print r,h}' /proc/$c/status 2>/dev/null; done | sort -n | tail -1)
    echo "$(date -u +%H:%M:%S) $P $r $h $img rustc $m"
  done
  sleep 2
done
