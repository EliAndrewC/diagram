---
kind: adopted
title: the sampler records the host's pressure and every other container's load beside this container's own
for: the coordinating session sees when another container on the host contends for disk and CPU, from inside its own container, without the GM telling it
measured: 2026-11-30
measurement: one host-diag call reading every libpod scope's cgroup (four scopes on the host) took 0.56 s wall and 0.14 s user, 0.07 s system CPU here (the task line's own reading, about 06:35Z, 0.2 s); that reading put this container's scope at 8,922,669,056 bytes against its own memory.current of 8,929,959,936 (0.08% apart, the other three 85% or more away), and the host's io full avg300 at 12.07 against this scope's 10.39, the GM's other container reading 16.51 io full avg60 while compiling; about 05:30Z the host-against-own gap was io full avg300 9.6 against 8.5 and cpu some avg60 11.3 against 10.4
command: make sampler-report [SINCE=<ISO UTC>] (the lines under the table: host against own, each other container, the samples unknown); time /host-scripts/claude-diagnostics/client/host-diag 'echo ok' (the door's cost); make rust-test CRATE=rust/gate/crates/measure (measure::sampler::others::tests)
falsifier: the sampler's samples landing late (two samples more than 15 s apart while it runs, the call's time showing between them), a host-diag call over TIMEOUT_MS more than once an hour, others_unknown on more than a tenth of an hour's samples while host-diag works by hand, or a scope taken for this container that is not (its id not this container's, from podman inspect on the host)
threshold: any of the falsifier's; TIMEOUT_MS (5000, a GUESS, about ten times the measured call) moves first, then the interval of the call (every sample now) to every Nth sample
cost: one ssh through host-diag a sample, about 0.2 to 0.6 s wall and 0.2 s of CPU, so about 2% of one core while a sampler runs, and the interval stretched by the call (five samples in 28 s at L7R_SAMPLE_S=5, a live run of 2026-11-30 06:09Z); a sample line grows from about 280 to about 1,000 bytes with four other containers, so the size bound moved from 4 to 16 MiB a file (MAX_BYTES, dev/audits/memory-sampler.md)
last-audited: 2026-11-30
cadence-days: 14
covers: rust/gate/crates/measure/src/measure/sampler/others.rs
covers: rust/gate/crates/measure/src/measure/sampler/report/contention.rs
covers: TIMEOUT_MS
covers: OWN_WITHIN
---

461 T230 (the GM 2026-11-30: "do we have monitoring in place to be aware when other Claude Code sessions are busy on the box
doing things which contend for resources ... Is that something that you're able to see or observe even indirectly from within
your container?"; and on host-diag, "yeah you can use that if it makes more sense"). Each sample now holds `host` (the
`/proc/pressure` files, every container's) and `own` (the cgroup's pressure files) as `[avg10, avg60, avg300]`, and `others`:
each other libpod scope's memory, io full and cpu some averages, CPU microseconds and the cores used since the last sample, and
bytes read and written - or `others_unknown` with why (no client, a failed or empty call, a call past `TIMEOUT_MS` with its process
group killed, no single scope matching this container's memory within `OWN_WITHIN`, 2%).

**Which scope is this container.** The cgroup paths inside the container do not name its host scope, so the match is by
`memory.current`, read just after the call; the task line's 2% (a GUESS) held with a margin of 85% to the nearest other on
2026-11-30. Two containers of near-equal memory make the reading unknown, never a guess.

Weighed and not taken: the host's processes or the Claude Code sessions' states (not reachable this way;
`~/.claude/host-request-container-load-monitor.md` asks the host for a monitor that names them); a call every Nth sample (the
cost is small, and the adjuster's avg60 rule reads every sample).
