#!/bin/bash
# 497 T69: one live look - each rustc, its parent cargo (or wrapper), the jobserver it was named, in the pool or not
date -u +%FT%TZ
for p in $(pgrep -x rustc); do
  args=$(tr '\0' ' ' </proc/$p/cmdline 2>/dev/null) || continue
  crate=$(grep -o -- '--crate-name [^ ]*' <<<"$args" | head -1 | cut -d' ' -f2)
  js=$(tr '\0' '\n' </proc/$p/environ 2>/dev/null | grep -E '^CARGO_MAKEFLAGS=' | grep -o 'jobserver-auth=[^ ]*' | head -1 | cut -d= -f2)
  case "$js" in fifo:*l7r-build-slots*) pool=POOL;; "") pool=NONE;; *) pool=OUT;; esac
  # walk up to the first cargo
  q=$p; chain=""; for i in 1 2 3 4 5 6; do q=$(ps -o ppid= -p $q 2>/dev/null | tr -d ' '); [ -z "$q" ] || [ "$q" -le 1 ] && break; c=$(ps -o comm= -p $q); chain="$chain>$c"; [ "$c" = cargo ] && break; done
  cargs=$(tr '\0' ' ' </proc/$q/cmdline 2>/dev/null | cut -c1-140)
  tgt=$(tr '\0' '\n' </proc/$q/environ 2>/dev/null | grep -E '^CARGO_TARGET_DIR=' | cut -d= -f2)
  echo "$pool rustc=$p crate=${crate:-?} js=${js:-none} cargo=$q$chain target=$tgt :: $cargs"
done
