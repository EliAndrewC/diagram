# one.sh <out-stem> <make words...>: one run through make, l7r-gate profiled, each git call's wall and processor time kept
cd /diagram/.worktrees/light1; S=$1; shift; rm -f /tmp/511-t56-git.log $S.prof* ; uptime | grep -o "load.*"
export TIMEFORMAT="$* : real %R user %U sys %S"
time (CPUPROFILE=$S.prof CPUPROFILE_FREQUENCY=100 CPUPROFILESIGNAL=12 LD_PRELOAD=/usr/lib/x86_64-linux-gnu/libprofiler.so.0 PATH=/tmp/511-t56-shim:$PATH make -s "$@" >$S.out 2>$S.err) &
for i in $(seq 300); do P=$(pgrep -f '/tool[s]?/.*[l]7r-gate record (record-owed|apply-edits)' | while read p; do [ "$(readlink /proc/$p/cwd)" = "$PWD" ] && echo $p; done | head -1); [ -n "$P" ] && break; sleep 0.05; done
sleep 0.2; [ -n "$P" ] && kill -12 $P; wait
echo "place notices $(grep -c 'record: waiting' $S.err)"; mv /tmp/511-t56-git.log $S.git
awk '{split($3,c,"+"); u=c[1]+c[2]; w=$2-$1; W+=w; U+=u; n++; if($0~/ log --format=%x00/){lw+=w;lu+=u;ln++}}END{printf "git calls %d: wall %.1f cpu %.1f; the history log %d: wall %.1f cpu %.1f\n",n,W,U,ln,lw,lu}' $S.git
python3 -I /tmp/511-t56-sym.py $S.prof.0 $(readlink /proc/self/fd/9 || echo $BINP) 'units::kept_or|translation::owed_in|answered::changed|units_of|modals::owed_in|apply|transcript|rounds|check_rounds::checks::[a-z_:]*$' | sed '/^-- self/,$d' | head -${LINES_OUT:-8}
