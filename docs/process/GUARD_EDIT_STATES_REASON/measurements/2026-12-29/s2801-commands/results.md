# A command a Python program runs (S2801, 2026-12-29)

Asked of `develop`'s kept guard (aa2d1bcf1f) and of the guard built from this change, each event with the main checkout as its directory:

| program | develop | changed |
|---|---|---|
| `os.system('sed -i s/a/b/ Makefile')` | passes | refused |
| `subprocess.run(['bash','-c','sed -i s/a/b/ Makefile'])` | passes | refused |
| `subprocess.run('sed -i s/a/b/ Makefile', shell=True)` | passes | refused |
| `subprocess.run(['rm','-r','scripts/make'])` | passes | refused |
| `subprocess.run(['cp','/tmp/rust.mk','-t','scripts/make'])` | passes | refused |
| `S='sed'`, then `subprocess.run([S,'-i','s/a/b/','Makefile'])` | passes | refused |
| `subprocess.run([*pre,'sed','-i','s/a/b/','Makefile'])` | passes | refused |
| `rm -r scripts/make` handed to a `def sh(c)` that runs it | passes | refused |
| the same through `sh = lambda c: os.system(c)` | passes | refused |
| `os.system('cat Makefile')` | passes | passes |
| `subprocess.run(['cp','Makefile',to])` | passes | passes |

`replay.py` asks both guards about each distinct Python command of seven days' transcripts that calls a runner of commands (`run(`, `Popen(`,
`system(` and their kin): 3,130 commands, 3,073 passed by both, 54 refused by both, none judged otherwise. Three had no pair of answers within
the script's 20 s limit, on a machine at a load of 45; the changed guard is a debug build, and `develop`'s guard alone took 19.5 s and over 20 s on two of them.

Time, seconds: `develop`'s release build had a median of 0.10 and a slowest hundredth of 0.78; this change's debug build 0.20 and 1.34. The two builds differ in kind, so
this is no measure of the change's own cost. On the slowest program `develop`'s code in a debug build took 16.9 s and this change's 10.3 s, one run each.

Both tables are of the build before the plan review's mend (a directory the program makes, and a `chdir`, are followed). The replay was not run again after it; the tests hold the
mend's cases. Of the three with no pair of answers, asked again with a longer limit: two pass both guards, and on the third
(`over-240-s.txt`) `develop`'s guard alone gave none in 240 s, a fault that stood before this change.
