#!/bin/sh
# count.sh <test program> <test>...: the programs and forks each test starts, by name, spy.c loaded before every program. Run from the
# crate's folder (rust/gate/crates/lane); the test program is what `make rust-test` built.
here=$(cd "$(dirname "$0")" && pwd); exe=$1; shift
at=$(mktemp -d /tmp/lane-child-programs.XXXXXX)
gcc -D_GNU_SOURCE -shared -fPIC -o "$at/spy.so" "$here/spy.c" -lpthread || exit 1
for t in "$@"; do
  : > "$at/started"
  TMPDIR=$at SPY=$at/started LD_PRELOAD=$at/spy.so MAKEFLAGS='' "$exe" --exact "$t" | grep 'test result'
  echo "$t: $(wc -l < "$at/started") programs and forks"; sort "$at/started" | uniq -c | sort -rn
done
