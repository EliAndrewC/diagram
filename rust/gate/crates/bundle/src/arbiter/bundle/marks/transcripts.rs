// Where each agent's transcript is, listed ONCE A RUN and not once a dispatch: the check state holds thousands of dispatches, most of
// whose transcripts are gone, and a search for a missing one goes through every session's folder. A search for each dispatch takes
// minutes of processor time where one listing takes a fraction of a second.

use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::sync::{LazyLock, OnceLock};

use serde_json::Value;

// The transcripts under a base directory, listed on the first lookup that needs the listing.
pub struct Transcripts {
    base: PathBuf,
    index: OnceLock<HashMap<String, PathBuf>>,
}

// This machine's own ([`super::transcripts_base`]), whose one listing every reader of the run shares.
pub static MACHINE: LazyLock<Transcripts> =
    LazyLock::new(|| Transcripts::new(&super::transcripts_base()));

fn listed(dir: &Path) -> impl Iterator<Item = PathBuf> {
    std::fs::read_dir(dir)
        .into_iter()
        .flatten()
        .flatten()
        .map(|e| e.path())
}

// Every `*/*/subagents/agent-<aid>.jsonl` under `base` by its agent, and every `*/*/subagents/workflows/*/agent-<aid>.jsonl`, where a
// workflow's agents are; of two of one agent, the first in sorted order.
fn index(base: &Path) -> HashMap<String, PathBuf> {
    let mut found: Vec<PathBuf> = listed(base)
        .flat_map(|project| listed(&project))
        .map(|session| session.join("subagents"))
        .flat_map(|sub| std::iter::once(sub.clone()).chain(listed(&sub.join("workflows"))))
        .flat_map(|dir| listed(&dir))
        .collect();
    crate::record::bundle::sort_paths(&mut found);
    let mut out = HashMap::new();
    for path in found {
        let name = path.file_name().unwrap_or_default().to_string_lossy();
        let aid = name
            .strip_prefix("agent-")
            .and_then(|n| n.strip_suffix(".jsonl"))
            .map(str::to_owned);
        if let Some(aid) = aid {
            out.entry(aid).or_insert(path);
        }
    }
    out
}

impl Transcripts {
    #[must_use]
    pub fn new(base: &Path) -> Self {
        Self {
            base: base.to_path_buf(),
            index: OnceLock::new(),
        }
    }

    // The transcript of dispatch `v`'s agent: the file the dispatch names (`transcript`, noted at its launch and its return by
    // `checks::rounds::placed`), else, where it names none or the file is gone, the listing's; none for a dispatch with no agent.
    #[must_use]
    pub fn of(&self, v: &Value) -> Option<PathBuf> {
        let named = v
            .get("transcript")
            .and_then(Value::as_str)
            .map(PathBuf::from)
            .filter(|p| p.is_file());
        if named.is_some() {
            return named;
        }
        let aid = match v.get("aid") {
            Some(Value::Null) | None => return None,
            Some(Value::String(s)) => s.clone(),
            Some(other) => other.to_string(),
        };
        self.index
            .get_or_init(|| index(&self.base))
            .get(&aid)
            .cloned()
    }
}

#[cfg(test)]
mod tests;
