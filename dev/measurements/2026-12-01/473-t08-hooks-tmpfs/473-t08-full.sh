#!/usr/bin/env bash
# the after arm: HOOKS_ALL=1 make hooks-test on the tmpfs, cgroup shmem sampled each 0.5 s (delta from its start), aborted past 9.7 GB
S=/tmp/claude-1000/-diagram/c6fd72d1-ab6c-4736-b723-0697a1f5ca51/scratchpad; mkdir -p /tmp/473t08c
cd /diagram/.clones/diagram-backlog-t270 || exit 1
sm() { awk '$1=="shmem"{print int($2/1048576)}' /sys/fs/cgroup/memory.stat; }
base=$(sm); s=$(date +%s); : > $S/473-t08-after.samples
TMPDIR=/tmp/473t08c HOOKS_ALL=1 make hooks-test > $S/473-t08-after.log 2>&1 & r=$!
while kill -0 $r 2>/dev/null; do
  c=$(( $(cat /sys/fs/cgroup/memory.current)/1048576 )); echo "$(date +%s) $(( $(sm) - base )) $c" >> $S/473-t08-after.samples
  [ $c -gt 9700 ] && { echo ABORT >> $S/473-t08-after.log; pkill -TERM -P $r; kill $r; }
  timeout 0.5 tail -f /dev/null
done
wait $r; echo "rc=$? wall=$(( $(date +%s) - s )) base-shmem=${base}MB" >> $S/473-t08-after.log
