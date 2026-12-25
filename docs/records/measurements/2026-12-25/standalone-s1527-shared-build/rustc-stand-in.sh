#!/bin/bash
R=$HOME/.rustup/toolchains/1.87.0-x86_64-unknown-linux-gnu/bin/rustc
a=" $* "
case "$a" in *"--print=sysroot "*|*"--print sysroot "*) $R "$@" | sed "s#^$HOME/.rustup/toolchains/1.87.0-x86_64-unknown-linux-gnu\$#/tmp/standalone-s1527-ws/sys#"; exit;; *--print*|*" -vV "*) exec $R "$@";; esac
case "$a" in *"--crate-name c"[0-9]*"--emit"*link*) ;; *) exec $R "$@";; esac
f=none; case "$CARGO_MAKEFLAGS$MAKEFLAGS" in *s1527-ws/fifo*) f=build-fifo;; ?*) f=other;; esac
echo "$(date +%s%N) + $$ $f" >> $EVLOG; sleep 1.5; $R "$@"; rc=$?; echo "$(date +%s%N) - $$ $f" >> $EVLOG; exit $rc
