# prof.sh <exe> <out>: callgrind over a spread of the tests: every 12th
cd /tmp; /tmp/standalone-s2348-run.sh $1 -- --list 2>/dev/null | grep ': test$' | sed 's/: test$//' | grep -v e2e | awk 'NR%12==3' > /tmp/standalone-s2348-sample
mapfile -t t < /tmp/standalone-s2348-sample
/tmp/standalone-s2348-run.sh $1 valgrind --tool=callgrind --callgrind-out-file=$2 -- --exact "${t[@]}" --test-threads=1 2>&1 | grep "refs\|test result"
callgrind_annotate --tree=caller --inclusive=yes --threshold=100 $2 > $2.tree
