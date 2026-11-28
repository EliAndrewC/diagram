#!/usr/bin/env bash
# T573: how long a warm incremental guard build (tool profile, through the wrapper) takes after a one-line edit
cd /diagram/.clones/diagram-backlog-t271 || exit 1
OUT=$1
W=scripts/hooks/l7r-guard.sh
t() { local t0=${EPOCHREALTIME/,/.}; L7R_GUARD_BUILD_SECS=900 $W --version </dev/null >/dev/null 2>&1; awk -v a="$t0" -v b="${EPOCHREALTIME/,/.}" -v k="$1" -v f="$2" -v l="$(cut -d' ' -f1 /proc/loadavg)" 'BEGIN{printf "%s\t%s\t%.1f\t%s\n",k,f,b-a,l}' >> "$OUT"; }
printf 'kind\tfile\tseconds\tload1\n' > "$OUT"
t first -
t noop -
for f in rust/guard/src/guards/make_only_hooks.rs rust/guard/shared/src/checks.rs rust/guard/src/main.rs rust/guard/shared/src/blocked.rs rust/guard/src/guards/make_only_hooks.rs rust/guard/shared/src/checks.rs; do
  printf '// t573 probe %s\n' "$RANDOM" >> "$f"
  t edit "$f"
done
git checkout -- rust/guard
t restore -
echo done >> "$OUT"
