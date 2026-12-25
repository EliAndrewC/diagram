mode=$1 t=$2 n=$3 stop=${4:-}; W=/tmp/standalone-s1527-ws; S=/tmp/standalone-s1527-dl/bin/sccache-v0.23.0-x86_64-unknown-linux-musl/sccache
cd $W/$t; rm -rf $W/tgt-$t; F=$W/fifo; rm -f $F; mkfifo $F; exec 7<>$F; head -c $n /dev/zero | tr '\0' + >&7
export EVLOG=$W/ev-$mode-$t.txt; : > $EVLOG
export RUSTC=$W/sys/bin/rustc CARGO_TARGET_DIR=$W/tgt-$t SCCACHE_DIR=$W/cache-$mode$stop SCCACHE_SERVER_UDS=$W/sock-$mode SCCACHE_ALLOW_INCREMENTAL=cache SCCACHE_BASEDIRS=$W/$t SCCACHE_BASEDIRS_VERBATIM_ENV_DEPS=CARGO_MANIFEST_DIR,CARGO_MANIFEST_PATH
if [ $mode != plain ]; then export RUSTC_WRAPPER=$S; $S --start-server >/dev/null 2>&1 7>&-; $S --zero-stats >/dev/null; fi
[ $mode = client ] && export SCCACHE_CLIENT_SIDE=1
export CARGO_MAKEFLAGS="-j --jobserver-auth=fifo:$F" MAKEFLAGS="-j --jobserver-auth=fifo:$F"
setsid cargo build --offline -q 7>&- 2>$W/err & c=$!
if [ -n "$stop" ]; then until [ -s $EVLOG ]; do sleep .1; done; sleep .3; kill -KILL -- -$c; k=$(grep -c + $EVLOG); sleep 3; echo "$mode STOPPED: started before=$k, starts after=$(( $(grep -c + $EVLOG)-k )), ran on to their end=$(grep -c -- ' - ' $EVLOG)"
else wait $c; rc=$?; back=$(timeout 1 dd bs=1 count=50 iflag=nonblock <&7 2>/dev/null | wc -c)
echo "$mode tree=$t bytes=$n rc=$rc most at once=$(sort -n $EVLOG | awk '$2=="+"{n++;if(n>m)m=n}$2=="-"{n--}END{print m+0}') compiles=$(grep -c + $EVLOG) jobserver=$(awk '{print $4}' $EVLOG|sort -u|xargs) bytes back=$back"; fi
[ $mode = plain ] || { $S --show-stats | grep -vE ' 0$|^$' | cut -c1-90; awk '/VmRSS/{print "server rss",$2,$3}' /proc/$($S --show-stats >/dev/null; fuser $W/sock-$mode 2>/dev/null | xargs | cut -d' ' -f1)/status 2>/dev/null; $S --stop-server >/dev/null 2>&1; }
