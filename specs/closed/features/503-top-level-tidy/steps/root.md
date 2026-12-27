# The root's dead caches in `/diagram`, deleted by hand

Load this file when: T52 has landed in `/diagram` and its dead caches are to be deleted.

All are untracked, so no landing removes them. Read in `/diagram` on 2026-12-26:

| what | what is in it | what wrote it | can it be made again |
|---|---|---|---|
| `.ruff_cache/` | 3 files, the newest folder of 2026-10-24: a tag, its own `.gitignore`, one cache entry | `ruff`, the Python linter; it is not installed here and the project's Python is gone | nobody needs it |
| `.rust-ext/` | 11 files of 2026-11-04: `l7r_phases`, the Rust phases built as a Python module, its stamp and its lock | the build of the module that Python loaded; its last code went with 444 T39 (c8b765f9ef) | nobody needs it |
| `l7r/diagram/.gencache/registry_rows.json` | gone already: neither `l7r/` nor `map-data/` holds a `.gencache` | the Python engine's cache | - |

The root's own `.gencache/` is the live cache of `rust/gate/crates/pool/src/cache.rs` and stays.

T52 takes the two folders' lines out of `.gitignore`, so from its landing until this is run `git status` in `/diagram` lists `.rust-ext/`
as untracked. The call lists the files, refuses where one is newer than the reading or is tracked, then deletes:

```bash
( set -euo pipefail; cd /diagram
  find .ruff_cache .rust-ext -type f -printf '%TY-%Tm-%Td %s %p\n' | sort
  [ -z "$(git ls-files .ruff_cache .rust-ext l7r/diagram/.gencache map-data/.gencache)" ]
  [ -z "$(find .ruff_cache .rust-ext -newermt 2026-12-26)" ]
  [ ! -e map-data/.gencache ]
  rm -r .ruff_cache .rust-ext
  [ ! -e .ruff_cache ]; [ ! -e .rust-ext ]; echo "OK: both gone" )
```

Its output is kept below this line.

```
2026-08-25 35 /diagram/.ruff_cache/.gitignore
2026-08-25 43 /diagram/.ruff_cache/CACHEDIR.TAG
2026-10-24 156 /diagram/.ruff_cache/0.15.22/12998859479920745688
2026-11-04 0 /diagram/.rust-ext/.l7r_phases.lock
2026-11-04 0 /diagram/.rust-ext/l7r_phases-0.1.0.dist-info/REQUESTED
2026-11-04 108 /diagram/.rust-ext/l7r_phases-0.1.0.dist-info/WHEEL
2026-11-04 1123808 /diagram/.rust-ext/l7r_phases/l7r_phases.cpython-314-x86_64-linux-gnu.so
2026-11-04 123 /diagram/.rust-ext/l7r_phases/__init__.py
2026-11-04 17 /diagram/.rust-ext/l7r_phases.stamp
2026-11-04 323 /diagram/.rust-ext/l7r_phases-0.1.0.dist-info/direct_url.json
2026-11-04 343 /diagram/.rust-ext/l7r_phases/__pycache__/__init__.cpython-314.pyc
2026-11-04 4 /diagram/.rust-ext/l7r_phases-0.1.0.dist-info/INSTALLER
2026-11-04 54 /diagram/.rust-ext/l7r_phases-0.1.0.dist-info/METADATA
2026-11-04 742 /diagram/.rust-ext/l7r_phases-0.1.0.dist-info/RECORD
OK: both gone, 2026-12-26
```
