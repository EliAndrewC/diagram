#!/bin/bash
# The trial and the five past decisions read again: one block each.
D=2026-12
say() { echo "=== $1"; shift; make --no-print-directory how-sure "$@"; }
say "8 against 12 builders, 12-25" MATTERS=2 BEFORE=$D-26T00:28:00Z..$D-26T02:28:00Z AFTER=$D-26T02:58:00Z..$D-26T04:50:00Z COUNTS="8 12"
say "6 against 8 builders, 12-21" MATTERS=2 BEFORE=$D-21T11:04:00Z..$D-21T15:28:00Z AFTER=$D-21T15:28:00Z..$D-21T19:52:00Z COUNTS="6 8"
say "5 against 6 builders, 12-17" MATTERS=2 BEFORE=$D-17T20:14:00Z..$D-17T23:17:00Z AFTER=$D-17T23:17:00Z..$D-18T02:20:00Z COUNTS="5 6"
say "8 against 9 builders, 12-22" MATTERS=2 BEFORE=$D-22T11:03:00Z..$D-22T19:51:00Z AFTER=$D-22T19:51:00Z..$D-23T04:39:00Z COUNTS="8 9"
say "8 against 10 compiler places, 12-23" MATTERS=2 BEFORE=$D-23T20:32:00Z..$D-24T00:22:00Z AFTER=$D-24T00:22:00Z..$D-24T04:12:00Z COUNTS="8 10"
say "Rust 1.87 against 1.100.1, incremental seconds, 12-16" MATTERS=10% BEFORE="8.6 24.9" AFTER="10.4 20.7" LESS=1
say "before a trial, all" MATTERS=2
say "before a trial, minutes" MATTERS=20% FIGURE=minutes
