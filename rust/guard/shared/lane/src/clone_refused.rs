// PROCESS: `POOL_TREES_KEPT_BUSY.no_handout_passes`
// The refusal that every handout meets because of the clone's own commits, on record. Before any tree is touched `make builder-tree`
// refuses a take while the coordinator's clone holds work that its hand-in's base lacks
// (`rust/gate/crates/task_tree/src/builder_tree/settled.rs`: at `hand-in-base` `staged` its own commits that `staging` lacks, which `make
// file-staged` files; at `origin` its commits that `origin/main` lacks, which are pushed first). That refusal is about the clone and not
// the task picked, so every take meets it, a lane repair's too, until `staging` or `origin/main` moves. It is therefore recorded with the
// two tips it was read against ([`record`], `pool-clone-refused.json` of the git common directory), and a take that passes the check clears
// it ([`clear`]). The Stop guard for an idle pool reads it ([`standing`]) and names the cause and its remedy once. Without it that Stop
// would name one pick after another that no handout can serve.
//
// The key is the tips of `staging` and `origin/main`, not the clone's HEAD. The HEAD grows with each filing the handout makes for the
// clone, which ends no refusal; filing onto `staging` or pushing to `origin/main` moves a tip, and the record then holds nothing. The tips
// are read from the files ([`tip`]), so that the Stop starts no git. A record that cannot be read or parsed holds nothing, since all it
// does is silence a reminder.
// PROCESS: GUESS - a refusal that ends some other way, such as a changed rule of a tool, holds the Stop's pick back until the next take clears it.

use std::path::{Path, PathBuf};

use serde_json::{json, Value};

// The record's file, in the git common directory.
pub const FILE: &str = "pool-clone-refused.json";

// `staging`'s branch.
pub const STAGING: &str = "refs/heads/staging";

// `origin/main`'s ref.
pub const MAIN: &str = "refs/remotes/origin/main";

// A refusal recorded: the tips it was read against (empty where a ref is missing), and what the take said.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Refused {
    // `staging`'s tip.
    pub staging: String,
    // `origin/main`'s tip.
    pub main: String,
    // The take's refusal, its cause and route.
    pub said: String,
}

impl Refused {
    // The wait, in one line, as the pool-idle Stop names it once.
    #[must_use]
    pub fn line(&self) -> String {
        format!(
            "pool-idle: a tree is free, but every handout is refused until staging or origin/main moves - builder-tree said: {} - the Stop is not held meanwhile (477 T133)",
            self.bare()
        )
    }

    // The refusal as `make builder-next` and the next dispatch of `make builder-done` say it in place of a pick.
    #[must_use]
    pub fn take(&self) -> String {
        format!(
            "make builder-tree refuses every take until staging or origin/main moves: {} (477 T133)",
            self.bare()
        )
    }

    // What the take said, less its `builder-tree: ` lead.
    fn bare(&self) -> &str {
        let said = self.said.trim();
        said.strip_prefix("builder-tree: ").unwrap_or(said)
    }
}

// The record's path under the git common directory `common`.
#[must_use]
pub fn path(common: &Path) -> PathBuf {
    common.join(FILE)
}

// The commit the ref `name` names in the git common directory `common`: its loose file, else its line of `packed-refs`; none where
// neither holds it.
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

// `staging`'s and `origin/main`'s tips under `common`, each empty where it is missing.
#[must_use]
pub fn tips(common: &Path) -> (String, String) {
    (
        tip(common, STAGING).unwrap_or_default(),
        tip(common, MAIN).unwrap_or_default(),
    )
}

// The refusal `said` recorded under `common` against the tips as they are now.
//
// # Errors
//
// The file could not be written.
pub fn record(common: &Path, said: &str) -> std::io::Result<()> {
    let (staging, main) = tips(common);
    let v = json!({"staging": staging, "main": main, "said": said});
    std::fs::write(path(common), v.to_string())
}

// No refusal recorded under `common`: a take passed the check. A missing record is no error.
//
// # Errors
//
// A record that stands could not be removed.
pub fn clear(common: &Path) -> std::io::Result<()> {
    match std::fs::remove_file(path(common)) {
        Err(e) if e.kind() != std::io::ErrorKind::NotFound => Err(e),
        _ => Ok(()),
    }
}

// The refusal recorded under `common` while it stands: its tips are `staging`'s and `origin/main`'s now. None where no record
// stands, it does not parse, or either tip moved.
#[must_use]
pub fn standing(common: &Path) -> Option<Refused> {
    let text = std::fs::read_to_string(path(common)).ok()?;
    let v: Value = serde_json::from_str(&text).ok()?;
    let r = Refused {
        staging: v["staging"].as_str()?.to_owned(),
        main: v["main"].as_str()?.to_owned(),
        said: v["said"].as_str().unwrap_or_default().to_owned(),
    };
    let (staging, main) = tips(common);
    (r.staging == staging && r.main == main).then_some(r)
}

#[cfg(test)]
mod tests;
