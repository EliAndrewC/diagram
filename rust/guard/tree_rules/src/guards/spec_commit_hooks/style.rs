// `style` (477 T512): A SPEC AGENT'S COMMIT CARRIES NO BRITISH SPELLING OF ITS OWN PROSE. On 2026-12-13 a spec cycle committed 488's
// research passes, copied whole into `specs/488-.../passes/` by a shell command the house-style hook corrects nothing of, with three
// British spellings in the pass notes' own words; `make quick`'s delta check failed lane-467's preflight on them, and its bisection
// ended on another task, landing nothing (33ed389713, 27f42b8f4c corrected them by hand). So a `spec-amend` or `spec-cycle` commit
// whose paths are its own (`super::judge`) is read once more: each line it adds (`git diff -U0` against `HEAD`, the index for a commit
// with no pathspec and no `-a`) is searched for the house-style table's words, and a word outside a quotation is refused, named with
// its house form. Only a quotation keeps another's spelling - the spans `house_style_hooks::british_outside_quotes` holds, those of
// the delta check - and the GM's own `request.md` (and its parts) is never read. `SPEC_COMMIT_OK="<reason>"` escapes, as for the paths.
// GUARD_EDIT_OK: 477 T512 - the spec-commit guard's house-style check

use std::path::Path;

use l7r_base::tool::ask_git_private;
use l7r_hooks::guards::house_style_hooks::british_outside_quotes;

use super::{pathspecs, short_flag, Commit};

// A finding: the path, its line, the word as written and its house form.
pub(crate) type Hit = (String, usize, String, String);

// The GM's own writing, never corrected: a feature's `request.md` and a split request's parts (477 T294).
fn verbatim(path: &str) -> bool {
    let Some((_, file)) = l7r_records::features::spec_dir::feature_of(path) else {
        return false;
    };
    match file.split_once('/') {
        None => file == "request.md",
        Some((dir, part)) => {
            dir == "request"
                && !part.contains('/')
                && Path::new(part)
                    .extension()
                    .is_some_and(|e| e.eq_ignore_ascii_case("md"))
        }
    }
}

fn prose(path: &str) -> bool {
    [".md", ".html", ".txt"].iter().any(|e| path.ends_with(e))
}

// Each path's added line numbers, read from a `-U0` diff.
fn added(diff: &str) -> Vec<(String, Vec<usize>)> {
    let mut out: Vec<(String, Vec<usize>)> = Vec::new();
    let mut line = 0;
    for raw in diff.lines() {
        if let Some(path) = raw.strip_prefix("+++ b/") {
            out.push((path.to_owned(), Vec::new()));
        } else if let Some(hunk) = raw.strip_prefix("@@ ") {
            line = hunk
                .split(' ')
                .find_map(|w| w.strip_prefix('+'))
                .and_then(|w| w.split(',').next())
                .and_then(|n| n.parse().ok())
                .unwrap_or(0);
        } else if raw.starts_with('+') && !raw.starts_with("+++") {
            if let Some((_, lines)) = out.last_mut() {
                lines.push(line);
            }
            line += 1;
        }
    }
    out
}

// Every British spelling outside a quotation on a line the commit adds to `paths`, in path and line order.
// PROCESS: HOUSE_STYLE_CORRECTED.spec_commit_read
pub(crate) fn hits(c: &Commit, paths: &[String]) -> Vec<Hit> {
    let paths: Vec<&str> = paths
        .iter()
        .map(String::as_str)
        .filter(|p| !verbatim(p))
        .collect();
    if paths.is_empty() {
        return Vec::new();
    }
    let dir = if Path::new(&c.repo).is_dir() {
        c.repo.as_str()
    } else {
        "."
    };
    let git = |args: &[&str]| ask_git_private(Path::new(dir), &c.repo, args).out;
    let staged = pathspecs(&c.args).is_empty() && !short_flag(&c.args, "--all", 'a');
    let mut query = vec!["diff", "-U0", "--no-color", "--no-ext-diff"];
    query.push(if staged { "--cached" } else { "HEAD" });
    query.push("--");
    query.extend(paths.iter().copied());
    let root = git(&["rev-parse", "--show-toplevel"]).trim().to_owned();
    let mut out = Vec::new();
    for (path, lines) in added(&git(&query)) {
        // the text as the commit takes it: the index's blob for a staged commit, else the working tree's file
        let body = if staged {
            git(&["show", &format!(":{path}")])
        } else {
            std::fs::read_to_string(Path::new(&root).join(&path)).unwrap_or_default()
        };
        let mut starts = vec![0];
        starts.extend(body.match_indices('\n').map(|(i, _)| i + 1));
        for (at, word, house) in british_outside_quotes(&body, prose(&path)) {
            let n = starts.partition_point(|s| *s <= at);
            if lines.contains(&n) {
                out.push((path.clone(), n, word, house));
            }
        }
    }
    out
}

// The refusal: each word with its line and house form, and the escape.
pub(crate) fn refusal(agent: &str, hits: &[Hit]) -> String {
    let listed = hits
        .iter()
        .take(10)
        .map(|(p, n, w, h)| format!("  {p}:{n}: {w} -> {h}"))
        .collect::<Vec<_>>()
        .join("\n");
    let more = if hits.len() > 10 {
        format!("\n  ... and {} more", hits.len() - 10)
    } else {
        String::new()
    };
    format!(
        "\n\u{1b}[1mBLOCKED: a {agent} commit carries British spellings in its own prose.\u{1b}[0m\n\
{listed}{more}\n\n\
Fix each, `git add`, recommit. Only a quotation keeps a source's spelling: put the source's own words in quotes (\"...\" in a \
prose file, a code span, 「」).\n\
To commit as it stands: {}=\"<reason, two words or more>\" in the command.\n",
        super::TOKEN
    )
}

#[cfg(test)]
mod tests;
