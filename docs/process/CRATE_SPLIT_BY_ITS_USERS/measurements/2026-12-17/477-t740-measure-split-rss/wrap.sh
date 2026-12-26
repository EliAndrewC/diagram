#!/usr/bin/env bash
# 477 T740 (T664's wrap.sh): RUSTC_WORKSPACE_WRAPPER - each workspace rustc run under /usr/bin/time -v, its peak RSS logged
rustc=$1; shift
name=; kind=lib; opt=?; src=
prev=
for a in "$@"; do
  case $prev in --crate-name) name=$a;; --crate-type) kind=$a;; esac
  case $a in --test) kind=test;; opt-level=*) opt=${a#opt-level=};; *.rs) src=$a;; esac
  prev=$a
done
[ -z "$name" ] && exec "$rustc" "$@"
tf=$(mktemp)
s=$(date +%s.%N)
/usr/bin/time -v -o "$tf" "$rustc" "$@"; rc=$?
e=$(date +%s.%N)
rss=$(awk -F': ' '/Maximum resident/{print $2}' "$tf")
printf '%s\t%s\t%s\t%s\t%s\t%.1f\t%s\t%s\n' "$T740_CFG" "$name" "$kind" "$opt" "$rss" "$(echo "$e - $s" | bc)" "$rc" "$src" >> "$T740_LOG"
rm -f "$tf"
exit $rc
