#!/bin/bash
# trial shim: caps the links at once at $T29_CAP (none: 0) by flock on $T29_LOCKS/<i>; keeps the inputs of each link in $T29_STASH
if [ -n "$T29_STASH" ]; then
  d=$(mktemp -d "$T29_STASH/l.XXXXXX"); args=()
  for a in "$@"; do case $a in *.o|*.rlib|*.rmeta|*.a) if [ -f "$a" ]; then n=$d/$(basename "$a"); ln "$a" "$n" 2>/dev/null || cp "$a" "$n"; a=$n; fi;; esac; args+=("$a"); done
  printf '%s\0' "${args[@]}" > "$d/args"
fi
s=$EPOCHREALTIME
if [ "${T29_CAP:-0}" -gt 0 ]; then
  until for ((i=0;i<T29_CAP;i++)); do exec {fd}>"$T29_LOCKS/$i"; flock -n $fd && break; exec {fd}>&-; false; done; do sleep 0.05; done
fi
t=$EPOCHREALTIME
/usr/bin/cc "$@"; rc=$?
[ -n "$T29_LOG" ] && echo "$s $t $EPOCHREALTIME $rc" >> "$T29_LOG"
exit $rc
