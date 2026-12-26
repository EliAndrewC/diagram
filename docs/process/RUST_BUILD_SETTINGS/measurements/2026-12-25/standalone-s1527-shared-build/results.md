# Do a shared compiler cache's compiles keep to the build's tokens, and stop with it? (S1527)

2026-12-25. S158 (`docs/process/RUST_BUILD_SETTINGS/measurements/2026-12-25/standalone-s158-shared-cache/results.md`) left both open. **Answer: yes, both**, whether
sccache 0.23.0 compiles in its server or in the wrapper cargo starts (`SCCACHE_CLIENT_SIDE=1`). The wrapper's is what is built.

| form | compilers at once, at most | jobserver each was named | token back | killed with 2 running: finished, started after |
|---|---|---|---|---|
| plain cargo | 2 | the build's fifo | yes | 0, 0 |
| compiled by the server | 2 | the build's fifo | yes | 0, 0 |
| compiled by the wrapper | 2 | the build's fifo | yes | 0, 0 |

- One byte in the fifo and cargo's own job make two at the most. Cargo takes a token for each wrapper it starts, and the wrapper compiles once.
- The kill was of the build's whole process group. A kill of cargo alone was not tried.
- The server took 5 MB with the wrapper compiling, 9 MB with the server compiling (`VmRSS`).
- **Not explained**: the first pair of runs with the stand-in got 0 of 6 hits in the second tree, in both forms. The same pair, run three
  times after, got 6 of 6. A miss is a plain compile.

## The built program

Two cold builds of three small crates in pool tree b5 (`e2e.sh`), a scratch target directory emptied before each: 0 of 32 compiles served,
then 32 of 32. The server was gone after each. Their times are not compared: the first may hold the build of the checks' own program.
A run cut off while it waited for its token left its server alive; such a one ends after 30 idle minutes. The server is now started after
that wait.

## Method

Six one-line crates in each of two trees, `run.sh <plain|server|client> <tree> <bytes in the fifo> [stop]`. `rustc-stand-in.sh` stands in a
sysroot of its own, since sccache finds the compiler through the sysroot; it logs each start and end, with the jobserver named, sleeps 1.5 s
and runs the real compiler.

**Void**: a first try with twelve crates of 1,500 functions, several compilers of about 1 GB at once. It filled the container's memory, was
killed, and gave no figure.
