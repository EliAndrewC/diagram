#!/usr/bin/env bash
# 473-t08-sample.sh <tmpdir> <out> : each second, the summed KB of the suites' TMPDIRs under <tmpdir> - on the disk by du,
# on a tmpfs by df through the wrap's /proc/<pid>/root - and the count of suites live; runs until killed
T=$1; O=$2; : > "$O"
while :; do
  disk=0; tm=0; n=0
  for d in "$T"/l7r-hooks-suite-*; do [ -d "$d" ] || continue; n=$((n+1)); k=$(du -sk "$d" 2>/dev/null | cut -f1); disk=$((disk + ${k:-0})); done
  for p in $(pgrep -f "^unshare --map-user=.* -U -- "); do :; done
  for p in $(pgrep -x sh); do
    a=$(tr '\0' ' ' < /proc/$p/cmdline 2>/dev/null) || continue
    case $a in "sh -c at=\$1 left=\$2"*) set -- $a; ;; *) continue ;; esac
    at=$(tr '\0' '\n' < /proc/$p/cmdline | sed -n '5p')
    u=$(df -k --output=used "/proc/$p/root$at" 2>/dev/null | tail -1 | tr -d ' ')
    tm=$((tm + ${u:-0}))
  done
  printf '%s %s %s %s %s\n' "$(date +%s)" "$n" "$disk" "$tm" "$(awk '$1=="shmem"{print int($2/1024)}' /sys/fs/cgroup/memory.stat)" >> "$O"
  timeout 1 tail -f /dev/null
done
