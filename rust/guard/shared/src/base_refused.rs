// PROCESS: `POOL_TREES_KEPT_BUSY.no_handout_passes`
//! THE HANDOUT'S BASE REFUSED (feature 470 T108): at `start-base` = `develop` a handout merges `origin/main` onto `develop`'s tip
//! as its tree's own base (`l7r-gate land --merge-main`, the task crate's `builder_tree/base.rs`), and a merge the taking's rules
//! cannot finish refuses the handout. That refusal stands for the PAIR of commits it was asked of: every handout over the same
//! `develop` and `origin/main` meets the same merge and is refused the same way, until the correctness tier moves `develop` or main
//! moves. So the refusal is recorded with its pair ([`record`], `pool-base-refused.json` of the git common directory), and the
//! pool-idle Stop guard, which would otherwise hold the coordinator's stop naming a free tree and a pick no handout can serve, reads
//! it ([`standing`]) and stays quiet while the pair is unchanged. WHY: on 2026-12-04 ~13:20-13:35Z, after take-main repair r213
//! landed on `staging` and before the correctness tier moved `develop`, every `make builder-brief` was refused so, and the guard
//! held three Stop turns in a row, each answered only with `POOL_IDLE_OK` (463 T148, 468 T153).
//!
//! THE TIPS ARE READ FROM THE FILES ([`tips`]): the loose ref, else its `packed-refs` line, in the common directory - the Stop guard
//! starts no git for them, and the handout records the pair it read the same way. A record whose pair no longer matches holds
//! nothing; one that cannot be read or parsed holds nothing (it only silences a nudge, so failing open costs one block).
// GUARD_EDIT_OK: feature 470 T108 - adding an operation, the handout's base refusal recorded for the pool-idle Stop

use std::path::{Path, PathBuf};

use serde_json::{json, Value};

/// The record's file, in the git common directory.
pub const FILE: &str = "pool-base-refused.json";

/// `develop`'s branch.
pub const DEVELOP: &str = "refs/heads/develop";

/// `origin/main`'s ref.
pub const MAIN: &str = "refs/remotes/origin/main";

/// A refusal recorded: the pair it was asked of, and what the handout said.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Refused {
    /// `develop`'s tip the merge was asked onto.
    pub develop: String,
    /// `origin/main`'s tip it was asked to merge.
    pub main: String,
    /// What the merge said (the files it stopped in).
    pub said: String,
}

impl Refused {
    /// The wait, in one line, as the pool-idle Stop names it once.
    #[must_use]
    pub fn line(&self) -> String {
        let short = |s: &str| s.get(..10).unwrap_or(s).to_owned();
        format!(
            "pool-idle: a tree is free, but every handout is refused while origin/main {} does not merge onto develop's tip {} ({}) - the pool waits for the correctness tier to move develop or for main to move; the Stop is not held meanwhile (470 T108)",
            short(&self.main),
            short(&self.develop),
            self.said.trim()
        )
    }
}

/// The record's path under the git common directory `common`.
#[must_use]
pub fn path(common: &Path) -> PathBuf {
    common.join(FILE)
}

/// The commit the ref `name` names in the git common directory `common`: its loose file, else its line of `packed-refs`; none where
/// neither holds it.
#[must_use]
pub fn tip(common: &Path, name: &str) -> Option<String> {
    let loose = std::fs::read_to_string(common.join(name)).unwrap_or_default();
    let loose = loose.trim();
    if !loose.is_empty() {
        return Some(loose.to_owned());
    }
    let packed = std::fs::read_to_string(common.join("packed-refs")).unwrap_or_default();
    packed.lines().find_map(|l| {
        let (sha, at) = l.split_once(' ')?;
        (at == name).then(|| sha.to_owned())
    })
}

/// `develop`'s and `origin/main`'s tips under `common`; none where either is missing.
#[must_use]
pub fn tips(common: &Path) -> Option<(String, String)> {
    Some((tip(common, DEVELOP)?, tip(common, MAIN)?))
}

/// The refusal over `develop` and `main` recorded under `common`, `said` what the merge said.
///
/// # Errors
///
/// The file could not be written.
pub fn record(common: &Path, develop: &str, main: &str, said: &str) -> std::io::Result<()> {
    let v = json!({"develop": develop, "main": main, "said": said});
    std::fs::write(path(common), v.to_string())
}

/// The refusal recorded under `common` while it stands: its pair is `develop`'s and `origin/main`'s tips now. None where no record
/// stands, it does not parse, or either tip moved.
#[must_use]
pub fn standing(common: &Path) -> Option<Refused> {
    let text = std::fs::read_to_string(path(common)).ok()?;
    let v: Value = serde_json::from_str(&text).ok()?;
    let r = Refused {
        develop: v["develop"].as_str()?.to_owned(),
        main: v["main"].as_str()?.to_owned(),
        said: v["said"].as_str().unwrap_or_default().to_owned(),
    };
    let (develop, main) = tips(common)?;
    (r.develop == develop && r.main == main).then_some(r)
}

#[cfg(test)]
mod tests;
