#!/usr/bin/env bash
# the tests of each module that start the real git, as the check in git_starts.rs is told them: crate dir, module, tests. told.sh <crate dir>...
T=/diagram/.worktrees/b7; dbg=$HOME/.cache/l7r-cargo-target/b7/debug/deps
for d in "$@"; do p=$(sed -n 's/^name *= *"\(.*\)"/\1/p' $T/$d/Cargo.toml | head -1); exe=$(ls -S $dbg/${p//-/_}-* | grep -v '[.][a-z]*$' | head -1)
t=$(mktemp -d /tmp/standalone-s2301-td.XXXX); at=$t.told; : > $at; cd $T/$d
env L7R_GIT_STARTS=$at PATH="$HOME/.cargo/bin:$PATH" TMPDIR=$t CARGO=$HOME/.cargo/bin/cargo CARGO_TARGET_DIR=$HOME/.cache/l7r-cargo-target/b7 CARGO_MANIFEST_DIR=$PWD CARGO_PKG_NAME=$p MAKELEVEL=1 MAKEFLAGS= GIT_CONFIG_COUNT=1 GIT_CONFIG_KEY_0=core.fsync GIT_CONFIG_VALUE_0=none timeout 300 $exe </dev/null > $t.out 2>&1
echo "# $d starts $(wc -l < $at) $(grep -o '[0-9]* passed; [0-9]* failed' $t.out)"; sort -u $at | grep :: | sed 's/::[^:]*$//' | sort | uniq -c | awk -v d=$d '{print d,$2,$1}'; rm -rf $t $at $t.out; done
