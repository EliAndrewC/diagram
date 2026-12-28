#!/bin/sh
# Each compiler-cache server standing now: pid, seconds alive, processor seconds, threads, and whether its socket's directory stands.
date -u +%Y-%m-%dT%TZ
for p in $(pgrep -x sccache); do
  [ "$(awk '/PPid/{print $2}' /proc/$p/status 2>/dev/null)" = 1 ] || continue
  s=$(tr '\0' '\n' </proc/$p/environ 2>/dev/null | sed -n 's/^SCCACHE_SERVER_UDS=//p')
  [ -d "${s%/*}" ] && d=there || d=GONE
  echo "$p $(ps -o etimes=,cputimes=,nlwp= -p $p) $d $s"
done
