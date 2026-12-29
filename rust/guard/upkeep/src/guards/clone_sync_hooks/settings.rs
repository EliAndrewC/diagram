// Keep a tree's untracked `.claude/settings.local.json` excluding the main checkout's root CLAUDE.md. A session's tree lies inside
// the main checkout, so a session working in one would load the root CLAUDE.md twice, about 7,000 tokens more at every turn. Only in
// such a tree; other keys are kept; a file that is not JSON is left alone, never overwritten, and the line returned says so.

use std::path::Path;

use serde_json::{Map, Value};

use karo_text::layout::Layout;

const KEY: &str = "claudeMdExcludes";

// The main checkout's CLAUDE.md, for a tree inside it: the layout resolver's main checkout, above `.clones/` or `.worktrees/`. None for
// the checkout itself, which loads its own copy once. Where no `.git` stands above the tree, the path is cut at its `.clones`
// component.
fn mirror_claude_md(clone: &Path) -> Option<String> {
    let real = clone.canonicalize().unwrap_or_else(|_| clone.to_path_buf());
    let mirror = if let Some(l) = Layout::of(&real) {
        l.main_checkout()
    } else {
        let parts: Vec<_> = real.components().collect();
        let at = parts.iter().position(|c| c.as_os_str() == ".clones")?;
        parts[..at].iter().collect()
    };
    (real != mirror && real.starts_with(&mirror))
        .then(|| mirror.join("CLAUDE.md").to_string_lossy().into_owned())
}

// What was done, as one line - empty when nothing needed doing.
pub(crate) fn ensure(clone: &Path) -> String {
    let Some(target) = mirror_claude_md(clone) else {
        return String::new();
    };
    let path = clone.join(".claude/settings.local.json");
    let mut data = Map::new();
    if path.is_file() {
        let text = std::fs::read_to_string(&path).unwrap_or_default();
        let parsed =
            serde_json::from_str::<Map<String, Value>>(if text.is_empty() { "{}" } else { &text });
        let Ok(read) = parsed else {
            return format!("clone-settings: {} is not JSON - left alone; add \"{KEY}\": [\"{target}\"] by hand", path.display());
        };
        data = read;
    }
    let mut excludes = data
        .get(KEY)
        .and_then(Value::as_array)
        .cloned()
        .unwrap_or_default();
    if excludes.iter().any(|v| v == target.as_str()) {
        return String::new();
    }
    excludes.push(Value::from(target.clone()));
    data.insert(KEY.to_owned(), Value::Array(excludes));
    let _ = path.parent().map(std::fs::create_dir_all);
    let text = serde_json::to_string_pretty(&data).unwrap_or_default();
    let _ = std::fs::write(&path, format!("{text}\n"));
    format!("clone-settings: {} now excludes the mirror's {target}, which every session in this clone loaded beside the clone's own copy (about 7,000 tokens a turn) - it takes effect at the next session start", path.display())
}

#[cfg(test)]
mod tests;
