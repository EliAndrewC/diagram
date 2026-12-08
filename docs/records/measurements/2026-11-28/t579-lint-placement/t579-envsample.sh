#!/bin/bash
S=/tmp/claude-1000/-diagram/c6fd72d1-ab6c-4736-b723-0697a1f5ca51/scratchpad/t579
for i in $(seq 1 3000); do
  for p in $(pgrep -u $(id -u) -f "clippy-driver.*l7r_" 2>/dev/null | head -3); do
    if tr '\0' '\n' < /proc/$p/environ 2>/dev/null | grep -E "^(RUSTC_WORKSPACE_WRAPPER|CLIPPY_ARGS|RUSTC_WRAPPER|CARGO_PRIMARY_PACKAGE|CLIPPY_[A-Z_]+|RUSTC|CARGO_PKG_NAME)=" > $S/t579-clippy-env.tmp && grep -q CLIPPY_ARGS $S/t579-clippy-env.tmp; then
      tr '\0' ' ' < /proc/$p/cmdline | cut -c1-2500 > $S/t579-clippy-cmdline.txt; mv $S/t579-clippy-env.tmp $S/t579-clippy-env.txt; exit 0; fi
  done
  sleep 0.03
done
