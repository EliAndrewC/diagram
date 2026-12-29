// What `make agent-model` files: the table of the agents' models and efforts, and the `model:` and `effort:` lines of an agent's own file.
// Such a change goes onto `develop` at once, as a file under `specs/` does: it is a setting, and the one check that reads it is asked of
// the commit laid there (`file_staged/whole.rs`). Any other word of an agent's file is its instructions, and waits for the promotion.

use std::path::Path;

use super::spec_files::file;

// The table of the agents' models and efforts.
pub(in super::super) const TABLE: &str = ".settings/agent-models.json";

// Whether `path` is an agent's own file, whose frontmatter holds its model and effort.
pub(in super::super) fn agent(path: &str) -> bool {
    path.strip_prefix(".claude/agents/")
        .is_some_and(|name| name.ends_with(".md") && !name.contains('/'))
}

// An agent file's text without its frontmatter's two tier lines; none where it has no frontmatter.
fn untiered(text: &str) -> Option<String> {
    let (head, body) = text.strip_prefix("---\n")?.split_once("\n---")?;
    let tier = |l: &&str| l.starts_with("model:") || l.starts_with("effort:");
    let kept: Vec<&str> = head.lines().filter(|l| !tier(l)).collect();
    Some(format!("{}\n---{body}", kept.join("\n")))
}

// Whether what `from`..`to` does to `path` is a change of agents' tiers alone. A file that either side lacks is new or gone, which is more.
// PROCESS: FILING_STRAIGHT_TO_DEVELOP.agent_tier_laid_at_once
pub(super) fn alone(tree: &Path, [from, to]: [&str; 2], path: &str) -> bool {
    if path != TABLE && !agent(path) {
        return false;
    }
    let (Ok((was, old)), Ok((is, new))) = (file(tree, from, path), file(tree, to, path)) else {
        return false;
    };
    was == is && (path == TABLE || untiered(&old).is_some_and(|o| untiered(&new) == Some(o)))
}
