// A change of comments alone compiles nothing in a builder's tree. The run of the tests a change reaches (`reaching.rs`) asks it of the
// delta it picks them from, before it takes a lock or a build slot, and ends there where [`alone`] says why nothing is owed:
//
// - every change is a comment or a document. For each kind of file (`comment_form::only`, in the gate's core):
//   - a `.rs` file is the same once its comments are taken out, `//`, `/* */` and the doc forms alike, the white space between two tokens
//     read as one space;
//   - in a shell, Makefile, Python, TOML or YAML file, each changed line is blank or a `#` comment (core's `comment_form::opener`);
//   - a `.md` file, any line;
//   - a data file (.json, .jsonl, .txt, .tsv, .csv, .log), a page (.html), a saved output (.out, .err) or a patch (.patch, .diff) under
//     `docs/` or `specs/`, any line: a record, a generated page or a saved measurement that no
//     crate compiles in. Told by its place and never by its name, or a tree of documents would read as code for each record its own
//     checks write that no list yet names. A setting under `.settings/` is code, since the tools are configured by it;
//   - a script a saved measurement ran, wherever that measurement stands (`karo_text::measurements`), any line;
//   - the citation baseline, where the change only takes rows out, as `check process-idents --prune` does.
//
//   No build, test or lint runs here. The develop-to-main promotion runs them all, so a comment that clippy refuses is red
//   there; the correctness tier tests no crate for its own comments (`changed::pick`).
// - in a light tree alone, every other change only deletes (`comment_form::deletes`), writes the research record or moves its data with
//   the bytes unchanged: nothing compiles there, its hand-in asks why a deletion is safe, and promotion tests it.
//
// Anything else runs its tests. So does a file that cannot be read, or a base that cannot be found: the run ends only where it is sure.
//
// The `.rs` reading compares the file's two sides with the comments taken out, and never judges by how a line looks: a line that opens
// with `//` inside a string literal is the string's, so a lexer (core's `comment_form::strip`) tells strings and char literals from
// comments and lifetimes. A file whose comments open with `#` is the same where its other lines are, in order; a `#` line after a line
// that ends in `\` continues a command, so it is code. What this cannot tell: a `#` line inside a shell heredoc, or in a string of
// several lines in TOML, YAML or Python, is data and is read as a comment. The promotion's checks run over it all the same.

use std::collections::BTreeSet;
use std::path::Path;

use karo_gate_comments::comment_form::deletes;
use karo_gate_comments::comment_form::only::more_than;

// PROCESS: CHECK_RUN_AT_LATEST_STAGE.comments_compile_nothing
// Why nothing is built or tested for the tree at `root`, whose `files` changed since the revision `base`; none where a check is owed.
pub(super) fn alone(root: &Path, base: &str, files: &BTreeSet<String>) -> Option<String> {
    let from = karo_gate_core::plan::git_line(root, &["merge-base", base, "HEAD"]);
    let code = more_than(root, &from, files.iter().map(String::as_str));
    if code.is_empty() {
        let n = files.len();
        return Some(format!("rust-checks: comments: the {n} changed file(s) change only comments, .md lines, data files and pages under docs/ (not .settings/) or specs/, a saved measurement's scripts or the citation baseline's pruned rows - nothing is built or tested here; the develop-to-main promotion does it (485 T58)"));
    }
    deleted(root, &from, &code)
}

// Why no crate's tests are asked of the `code` changed in the light tree at `root`: it only deletes, writes the research record or
// moves its data with the bytes unchanged. None in a Rust builder's tree, or where its hand-in would be turned back.
fn deleted(root: &Path, from: &str, code: &[String]) -> Option<String> {
    if !karo_text::builder_pool::is_light(root) {
        return None;
    }
    let read = deletes::read(root, from, code).ok()?;
    if !read.stops().is_empty() {
        return None;
    }
    if !read.lost {
        return Some(format!("rust-checks: comments: {} file(s) of the research record are written and {} moved, their bytes unchanged, and no crate compiles one in - no build, test or lint runs in a light tree; promotion tests them", read.record.len(), read.moved.len()));
    }
    Some(format!("rust-checks: comments: {} file(s) are gone or only lose code, and no build, test or lint runs in a light tree; the hand-in asks for a line of MSG's body, `{} <what goes> - <why it is safe>`, and promotion tests it", code.len() - read.record.len() - 2 * read.moved.len(), deletes::SAFE))
}
