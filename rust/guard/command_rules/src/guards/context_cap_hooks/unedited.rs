// The notice to a code builder far into its context with no edit made: most of those pass the cap before their hand-in,
// so it is told, while it still has the room, to build one part of its task and file the rest.
//
// It is judged once a builder, at its first call past [`notice_at`]: an edit made by then is made for good. An edit is a
// file of its tree that git says has changed and that was written since its session began, whatever tool wrote it, so
// the work an earlier builder of the task left in the tree is not taken for its own. Anything that will not read says
// nothing.
//
// Only a builder that can hand in one part and file the rest is told: its brief has a `STOP POINT` and names a task, not
// a lane repair, and is no measurement's or fix-up's.

use std::path::{Path, PathBuf};
use std::time::{Duration, UNIX_EPOCH};

use serde_json::json;

use karo_hooks::protocol::{Answer, OnPass};
use karo_lane_facts::builder_brief::{parse, Marker};

// The context, in tokens, past which a builder with no edit made is told so, under the default cap. Of the builders at
// 200,000 or more at their first edit 77% passed the cap, against 33% of those from 150,000.
// PROCESS: BUILDER_CONTEXT_CAP.unedited_told
const UNEDITED_TOKENS: u64 = 200_000;

// The notice's place under the cap `cap`: the same share of it as [`UNEDITED_TOKENS`] is of the default.
pub(super) const fn notice_at(cap: u64) -> u64 {
    cap.saturating_mul(UNEDITED_TOKENS) / super::CONTEXT_CAP_TOKENS
}

// What the first look past [`notice_at`] found, to be marked at `mark` so that no later call looks again.
#[derive(Debug, PartialEq, Eq)]
pub(super) struct Look {
    pub agent: String,
    pub tokens: u64,
    pub mark: PathBuf,
    // The builder's tree where it holds no edit of its own; None where one stands and nothing is said.
    pub bare: Option<PathBuf>,
}

// The look at the builder `b`, `tokens` into its context, on a call of `tool`; None where it was looked at before, is no
// builder this is for, or is making an edit in this very call, which the next call sees.
// PROCESS: BUILDER_CONTEXT_CAP.unedited_told
pub(super) fn look(b: &super::Builder, tokens: u64, tool: &str) -> Option<Look> {
    let mark = super::common_of(&b.tree)
        .join("karo-said")
        .join(format!("{}.unedited", b.agent));
    if mark.exists() || matches!(tool, "Edit" | "Write" | "NotebookEdit") {
        return None;
    }
    let tree = parted(&super::split::brief(&b.own))?.tree;
    if !tree.join(".git").exists() {
        return None;
    }
    let began = super::first_timestamp(&b.own).unwrap_or_default();
    Some(Look {
        agent: b.agent.clone(),
        tokens,
        mark,
        bare: (!edited(&tree, &began)).then_some(tree),
    })
}

// The marker of a `brief` whose task may be handed in by a part.
fn parted(brief: &str) -> Option<Marker> {
    super::own::of(brief, None)?;
    let whole = |m: &Marker| matches!(m.kind.as_str(), "measurement" | "fixup");
    parse(brief).filter(|m| !whole(m) && super::split::is_code(brief))
}

// Whether `tree` holds a change written since `began`, a time as `stamp` writes it. A file deleted has no time and
// counts, as every change does where `began` is no time.
fn edited(tree: &Path, began: &str) -> bool {
    let second = began.split('.').next().unwrap_or_default();
    let began = karo_os::iso::epoch(&format!("{second}Z")).max(0.0);
    let since = UNIX_EPOCH + Duration::from_secs_f64(began);
    karo_base::untracked::moved(tree).iter().any(|p| {
        std::fs::symlink_metadata(tree.join(p))
            .and_then(|m| m.modified())
            .map_or(true, |t| t >= since)
    })
}

// The mark, written once the call has passed every guard, so that a notice another guard's refusal drops is said at the
// next call.
pub(super) fn marked(mark: &Path) -> Answer {
    Answer::OnPass(OnPass {
        apply: |with| {
            let mark = PathBuf::from(super::text(with, "mark"));
            let _ = mark.parent().map(std::fs::create_dir_all);
            let _ = karo_os::file_swap::put(&mark, b"");
        },
        with: json!({ "mark": mark }),
    })
}

// The notice itself.
pub(super) fn notice(tokens: u64, cap: u64, tree: &Path) -> String {
    format!(
        "context-cap: this builder's context is {tokens} tokens and it has edited nothing in {}. Most builders this far in at their \
first edit pass the cap of {cap}, where only a handoff is let through, with code never compiled.\n\
Stop reading. Build one part of the task that compiles with its tests, file each part left \
(`make task-add F=<feature> KIND=<kind>/<domain> TITLE=\"<the part, its paths>\"`), and hand in.",
        tree.display()
    )
}

#[cfg(test)]
mod tests;
