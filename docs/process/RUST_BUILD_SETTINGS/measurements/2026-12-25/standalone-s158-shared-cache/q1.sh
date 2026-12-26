#!/bin/bash
R=/tmp/standalone-s158-run.sh; S=$(ls /tmp/standalone-s158-dl/bin23/*/sccache)
C=rust/guard/shared/check_rounds,rust/guard/shared/lane_facts
B="RUSTC_WRAPPER=$S SCCACHE_BASEDIRS_VERBATIM_ENV_DEPS=CARGO_MANIFEST_DIR,CARGO_MANIFEST_PATH SCCACHE_ALLOW_INCREMENTAL=cache"
b() { echo "$B SCCACHE_BASEDIRS=/tmp/standalone-s158-$1"; }
$R plain-a a pa cold $C
$R plain-b b pb cold $C
$R prime-a a ca cold $C $(b a)
$R same-newdir a ca2 cold $C $(b a)
$R other-tree b cb cold $C $(b b)
$R other-nobase b cb2 cold $C RUSTC_WRAPPER=$S SCCACHE_ALLOW_INCREMENTAL=cache
echo DONE; exec /tmp/standalone-s158-q3.sh
