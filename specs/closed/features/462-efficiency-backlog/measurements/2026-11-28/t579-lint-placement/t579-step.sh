#!/bin/bash
# usage: t579-step.sh <label> <mode: plain|wrap|clippy1|clippy2> ; one timed cargo call in the scratch copy, scratch target
export PATH=$HOME/.cargo/bin:$PATH
S=/tmp/claude-1000/-diagram/c6fd72d1-ab6c-4736-b723-0697a1f5ca51/scratchpad/t579
cd $S/t579-copy
export CARGO_TARGET_DIR=$S/t579-target CARGO_BUILD_JOBS=${JOBS:-4}
M=rust/gate/crates/${CRATE:-lane}/Cargo.toml
label=$1; mode=$2; out=$S/t579-out/$label; mkdir -p $S/t579-out
case $mode in
 plain)   cmd=(cargo test --no-run --offline --message-format=json --quiet --manifest-path $M);;
 wrap)    export RUSTC_WORKSPACE_WRAPPER=$HOME/.rustup/toolchains/1.87.0-x86_64-unknown-linux-gnu/bin/clippy-driver CLIPPY_ARGS="${CLIPPY_ARGS_SET-}"
          cmd=(cargo test --no-run --offline --message-format=json --quiet --manifest-path $M);;
 clippy1) cmd=(cargo clippy --quiet --all-targets --offline --message-format=json --manifest-path $M -- -D warnings);;
 clippy2) cmd=(cargo clippy --quiet --all-targets --all-features --offline --message-format=json --manifest-path $M -- -D warnings);;
esac
l0=$(cut -d' ' -f1 /proc/loadavg)
/usr/bin/time -f '%e %U %S %M' -o $out.time "${cmd[@]}" >$out.json 2>$out.err; code=$?
read wall user sys rss < $out.time
fresh=$(grep -c '"reason":"compiler-artifact".*"fresh":true' $out.json); built=$(grep -c '"reason":"compiler-artifact".*"fresh":false' $out.json)
builtm=$(grep '"reason":"compiler-artifact".*"fresh":false' $out.json | grep -c 'l7r_')
msgs=$(grep -c '"reason":"compiler-message"' $out.json)
du=$(du -sm $CARGO_TARGET_DIR | cut -f1)
echo "$(date -u +%H:%M:%S) $label mode=$mode code=$code wall=${wall}s user=${user}s sys=${sys}s cpu=$(echo "$user + $sys" | bc)s maxrss=${rss}KB built=$built (members $builtm) fresh=$fresh messages=$msgs target=${du}MB load=$l0" | tee -a $S/t579-trial.log
