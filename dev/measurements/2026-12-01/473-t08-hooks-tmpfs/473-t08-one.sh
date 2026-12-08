#!/usr/bin/env bash
# 473-t08-one.sh <guard> <suite>: run one suite through hookrun.sh (tmpfs), report its shmem delta peak; abort past 9.7 GB cgroup
S=/tmp/claude-1000/-diagram/c6fd72d1-ab6c-4736-b723-0697a1f5ca51/scratchpad; W=$S/473-t08-w; mkdir -p $W /tmp/473t08a
cd /diagram/.clones/diagram-backlog-t270 || exit 1
sm() { awk '$1=="shmem"{print int($2/1048576)}' /sys/fs/cgroup/memory.stat; }
base=$(sm)
( env -u HOOKS_SHIM TMPDIR=/tmp/473t08a L7R_GUARD_FRESH="$(L7R_GUARD_PRINT_FRESH=1 scripts/hooks/l7r-guard.sh 2>/dev/null </dev/null)" bash tests/hooks/hookrun.sh --swept $W $S/473-t08-scratchgit "$1" "$2" sha ) & r=$!
peak=0
while kill -0 $r 2>/dev/null; do
  d=$(( $(sm) - base )); [ $d -gt $peak ] && peak=$d
  [ $(( $(cat /sys/fs/cgroup/memory.current)/1048576 )) -gt 9700 ] && { echo ABORT; pkill -TERM -P $r; kill $r; }
  timeout 0.5 tail -f /dev/null
done
wait $r; echo "$1 rc=$(cat $W/$1.rc) secs=$(cat $W/$1.s) shmem-peak=${peak}MB"; tail -2 $W/$1.log
