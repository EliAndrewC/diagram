#!/usr/bin/env bash
# run.sh <exe> <prefix cmd...> -- <test args>
exe=$1; shift; pre=(); while [ "$1" != "--" ]; do pre+=("$1"); shift; done; shift
cd /diagram/.worktrees/b4/rust/gate/crates/lane_tier; t=$(mktemp -d /tmp/standalone-s2348-tmp.XXXX)
env PATH="$HOME/.cargo/bin:$PATH" TMPDIR=$t CARGO_MANIFEST_DIR=$PWD CARGO_PKG_NAME=l7r_gate_lane_tier MAKELEVEL=1 MAKEFLAGS= GIT_CONFIG_COUNT=1 GIT_CONFIG_KEY_0=core.fsync GIT_CONFIG_VALUE_0=none "${pre[@]}" $exe "$@" </dev/null
rm -rf $t
