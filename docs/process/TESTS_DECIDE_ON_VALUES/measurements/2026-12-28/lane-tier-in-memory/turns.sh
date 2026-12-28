# turns.sh <rounds> <exe>...: wall, user, system seconds of a run at 8 threads, e2e left out, the programs by turns
n=$1; shift; TIMEFORMAT='%R %U %S'
for r in $(seq $n); do for e in "$@"; do s=$( { time /tmp/standalone-s2348-run.sh $e -- --test-threads=8 --skip e2e >/dev/null 2>&1; } 2>&1 ); echo "$(basename $e) $s load $(cut -d' ' -f1 /proc/loadavg)"; done; done
