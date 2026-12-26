#!/bin/bash
# two-trees-setup.sh - the two exports two-trees.sh builds
cd /diagram/.worktrees/b9
for t in a b; do rm -rf /tmp/standalone-s1572-$t; mkdir /tmp/standalone-s1572-$t; git archive HEAD rust .cargo scripts Makefile docs/settings | tar -x -C /tmp/standalone-s1572-$t; done
cp rust/guard/shared/base/src/lib.rs /tmp/standalone-s1572-base-orig
du -sh /tmp/standalone-s1572-a
