# 497 T93: builders.rs's agent readers (lines 47-197 and prompt_text) moved to l7r_event_log's agents.rs; the rest kept.
import sys
root = sys.argv[1]
src = f"{root}/rust/guard/shared/queue/src/guards/set_down_hooks/builders.rs"
L = open(src).read().split("\n")
# 1-based: 47..197 moved; 198..end kept (brief_text, prompt_text); prompt_text (210..214) moved too
moved = L[46:197]
tail = L[197:]
k = next(i for i, l in enumerate(tail) if l.startswith("// An agent's prompt"))
prompt = tail[k:]
kept_tail = tail[:k]
head = L[:46]
header = """// AN AGENT'S BUILDER, READ FROM ITS META AND ITS PROMPT (449 T268, 451 T161; moved out of `set_down_hooks/builders.rs` by 497 T93, so
// the event log's booking of a line builds on no crate of the builders' queue): which running agents are builders and of which tasks,
// a page session's brief, an agent's dispatcher. The set-down guard, the Stop hook's and the check bundles' guards read them too.

use std::path::{Path, PathBuf};
use std::sync::LazyLock;

use fancy_regex::Regex;

use serde_json::Value;

fn re(pattern: &str) -> Regex {
    l7r_base::regex::build(pattern).unwrap_or_else(|e| unreachable!("{e}"))
}

// A builder's brief: the description of an agent the session dispatched (its meta's `spawnDepth` 1) opening with its feature number
// ([`builder_brief`]; 449 T268 dropped the `T<n>` it had to follow, so a bundle's brief is one).
static BRIEF: LazyLock<Regex> = LazyLock::new(|| re(r"^\\s*(\\d{3})\\b"));
// A task id in a brief, or a range of them (`T289-T300`, 451 T156): the first id's number and letter, the last's.
static TASK_ID: LazyLock<Regex> = LazyLock::new(|| re(r"\\bT(\\d+)([a-z]?)(?:-T(\\d+)([a-z]?))?\\b"));
"""
body = "\n".join(moved + [""] + prompt)
body = body.replace("fn meta(dir", "pub fn meta(dir").replace("pub(super) fn parent_of", "pub fn parent_of")
body = body.replace("pub(super) fn task_ids", "#[must_use]\npub fn task_ids").replace("fn prompt_text(", "pub fn prompt_text(")
body = body.replace("#[must_use]\npub fn parent_of", "pub fn parent_of")
body = body.replace("// The agent that dispatched agent `id`", "// The agent that dispatched agent `id`")
out = header + "\n" + body.rstrip("\n") + "\n\n#[cfg(test)]\n#[path = \"agents_tests.rs\"]\nmod tests;\n"
open(f"{root}/rust/guard/shared/event_log/src/agents.rs", "w").write(out)
kept = "\n".join(head + kept_tail).rstrip("\n") + "\n"
open(src, "w").write(kept)
