#!/usr/bin/env bash
# T573, after: one comment line added to a shared-crate source, then one call of the wrapper - marked a hook's (the new path) or not
# (the wait as it was) - timed; the detached build is waited out on guard.lock before the next run
cd /diagram/.clones/diagram-backlog-t271 || exit 1
W=scripts/hooks/l7r-guard.sh; LOCK=$HOME/.cache/l7r-cargo-target/diagram-backlog-t271/guard.lock; f=rust/guard/shared/src/checks.rs
printf 'call\tseconds\tthe detached build ended after\tload1\n'
for k in hook plain hook plain hook plain; do
  printf '// t573 probe %s\n' "$RANDOM" >> "$f"
  t0=${EPOCHREALTIME/,/.}
  if [ $k = hook ]; then L7R_GUARD_HOOK=1 $W --version </dev/null >/dev/null 2>&1; else $W --version </dev/null >/dev/null 2>&1; fi
  t1=${EPOCHREALTIME/,/.}; flock -w 300 "$LOCK" true; t2=${EPOCHREALTIME/,/.}
  awk -v k=$k -v a=$t0 -v b=$t1 -v c=$t2 -v l="$(cut -d' ' -f1 /proc/loadavg)" 'BEGIN{printf "%s\t%.2f\t%.1f\t%s\n",k,b-a,c-a,l}'
done
git checkout -- rust/guard
$W --version </dev/null >/dev/null 2>&1
