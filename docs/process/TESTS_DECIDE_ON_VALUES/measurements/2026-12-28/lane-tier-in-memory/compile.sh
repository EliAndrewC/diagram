# compile.sh: processor seconds to compile held_git alone from nothing at opt-level 0 and 2, by turns, plain and with coverage
cd /diagram/.worktrees/b4/rust/guard/shared/held_git; TIMEFORMAT='%R %U %S'
ext=$(ls -t $HOME/.cache/l7r-cargo-target/b4/debug/deps/libfancy_regex-*.rmeta | head -1); d=$(dirname $ext)
o=$(mktemp -d /tmp/standalone-s2348-o.XXXX)
for r in 1 2 3; do for l in 0 1 2; do for c in "" "-Cinstrument-coverage"; do
s=$( { time rustc --edition 2021 --crate-type rlib --crate-name l7r_held_git src/lib.rs -Copt-level=$l -Cdebug-assertions=on $c -L dependency=$d --extern fancy_regex=${ext%.rmeta}.rlib --out-dir $o >$o/log 2>&1; } 2>&1 ); echo "O$l $c $s $(grep -c ^error $o/log)"; done; done; done; rm -rf $o
