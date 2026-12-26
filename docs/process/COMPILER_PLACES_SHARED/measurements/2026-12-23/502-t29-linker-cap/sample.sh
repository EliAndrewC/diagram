#!/bin/bash
# every 1 s: time, live rust-lld count, their anon and file RSS KiB, rustc count, D-state lld, io full avg10
end=$((SECONDS+$1))
while [ $SECONDS -lt $end ]; do
 n=0 a=0 f=0 d=0 r=0
 for p in /proc/[0-9]*; do
  read -r c < $p/comm || continue
  case $c in rustc) r=$((r+1));; rust-lld|ld.lld|lld)
   s=$(cat $p/status) || continue
   [[ $s =~ RssAnon:[[:space:]]*([0-9]+) ]] || continue; n=$((n+1)); a=$((a+BASH_REMATCH[1]))
   [[ $s =~ RssFile:[[:space:]]*([0-9]+) ]] && f=$((f+BASH_REMATCH[1])); [[ $s =~ State:[[:space:]]*D ]] && d=$((d+1));;
  esac
 done 2>/dev/null
 read -r _ x _ < <(grep full /proc/pressure/io)
 echo "$(date -u +%T) $n $a $f $r $d ${x#avg10=}"
 sleep 1
done
