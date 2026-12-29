// THE TEXT FILES A FEATURE IS WORKED IN, read and changed by a line: `record found list|close` ([`found`], behind `make found-list` and
// `make found-close`), `record stale-terms` and `record stale-dirs` ([`stale_terms`], behind `make stale-terms` and the guard of a later
// review round), and `coord lines|append` ([`coord`], behind `make lines` and `make append`). The first three keep the word `record`,
// which guards and scripts already ask them by; `programs/rest` hands a call here where [`asked`] says so.

pub mod coord;
pub mod found;
pub mod stale_terms;

use karo_gate_core::Reply;

// Whether `karo-gate record <args>` is one of this crate's.
// None is so heavy that its calls must take turns on the machine: the peaks were 8 MB (`found`) and 29 MB (`stale-dirs`), measured
// 2026-12-23; `stale-terms`, git's own search, was not measured.
#[must_use]
pub fn asked(args: &[String]) -> bool {
    matches!(
        args.first().map(String::as_str),
        Some("found" | "stale-terms" | "stale-dirs")
    )
}

// `karo-gate record <args>`, where [`asked`] took it.
#[must_use]
pub fn cli(args: &[String]) -> Reply {
    let rest = args.get(1..).unwrap_or(&[]);
    match args.first().map(String::as_str) {
        Some("stale-terms") => stale_terms::cli(rest),
        Some("stale-dirs") => stale_terms::dirs_cli(rest),
        _ => found::cli(rest),
    }
}

// `karo-gate coord <args>`, read with this process's environment and working directory.
#[must_use]
pub fn coord_cli(args: &[String]) -> Reply {
    coord::cli(
        args,
        &coord::Env {
            cwd: std::env::current_dir().unwrap_or_default(),
            var: &|k| std::env::var(k).ok(),
        },
    )
}

// the git in memory its tests ask through `karo_git_seam` (S2363)
#[cfg(test)]
use karo_held_git as _;

#[cfg(test)]
mod tests;
