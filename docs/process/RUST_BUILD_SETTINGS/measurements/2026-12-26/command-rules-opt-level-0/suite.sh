K=/diagram/.git/l7r-tmp-kept/builders/standalone-s1594-w; cd $K/src/rust/guard/command_rules
TIMEFORMAT='%R %U %S'
for r in 1 2 3 4 5 6 7 8 9; do for x in o0:fa4c3261040f9e6e o2:0d106d68c1cdb2e2; do
echo "${x%%:*} $( { time env -i HOME=$HOME PATH=$PATH TMPDIR=$K/tmp CARGO_MANIFEST_DIR=$PWD $K/target/debug/deps/l7r_guard_command_rules-${x#*:} --test-threads=4 >/dev/null 2>&1; } 2>&1 )"; done; done
