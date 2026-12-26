#!/bin/bash
# builds.sh <reps>: the 12 crates' test binaries relinked by cargo under each cap, cold (the target's files dropped from the page cache) and warm
W=/tmp/502-t29-m
. /diagram/.worktrees/b3/scripts/hooks/lib/build-slot.sh; build_slot_cargo $HOME/.cargo/bin/cargo; build_slot_take "502 T29 trial (pid $$): 16 relinks" "" /diagram/.worktrees/b3 trial build; trap build_slot_drop EXIT
for ((r=0;r<$1;r++)); do
 for ck in $(printf '%s\n' {0,2,3,4}:{cold,warm} | shuf --random-source=<(yes $r)); do
  c=${ck%:*} k=${ck#*:}
  for x in $(cat $W/crates); do find $W/target/debug/deps -maxdepth 1 -name "$x-*" ! -name '*.*' -delete; done
  sync -f $W/target
  if [ $k = cold ]; then find $W/target/debug -type f -size +8k -exec python3 -c 'import os,sys
for f in sys.argv[1:]:
    d=os.open(f,os.O_RDONLY); os.posix_fadvise(d,0,0,os.POSIX_FADV_DONTNEED); os.close(d)' {} +; else find $W/target/debug/deps -type f -exec cat {} + > /dev/null; fi
  : > $W/links-$c-$k-$r.txt; io0=$(awk '/full/{sub("total=","",$5);print $5}' /proc/pressure/io)
  $W/build.sh $c-$k-$r $c $(cat $W/crates) > $W/b.out 2>&1
  io1=$(awk '/full/{sub("total=","",$5);print $5}' /proc/pressure/io)
  awk -v l=$c-$k-$r -v i=$((io1-io0)) -v L="$(cut -d' ' -f1 /proc/loadavg)" '{n++; w+=$2-$1; if(!s||$1<s)s=$1; if($3>e)e=$3; b[n]=$1; d[n]=$3; t+=$3-$2} END{for(i2=1;i2<=n;i2++){k=0;for(j=1;j<=n;j++)if(b[j]<=b[i2]&&d[j]>b[i2])k++; if(k>m)m=k}; printf "  %s links=%d link_span=%.1f link_s=%.1f waited_s=%.1f wanted_max=%d iofull_s=%.1f load=%s\n",l,n,e-s,t,w,m,i/1e6,L}' $W/links-$c-$k-$r.txt >> $W/runs.txt
 done
done
