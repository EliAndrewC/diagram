// What a script, or a write whose files the command does not name, changed, judged once it has run. The shell route reads a command's
// words and the text of a Python script, and either can build a path it cannot follow (one read from a file, or kept in a list that a
// loop builds); a shell, Perl or Node script file it does not read at all; and a `sed -i` whose files a search lists, in a variable or
// through `xargs`, names none of them. So such a command leaves a mark before it runs, and git is asked after it which guard files
// stand changed: one written or deleted since the mark, committed by the command or not, with no
// reason in the command and no permit, is told.

use std::path::{Path, PathBuf};
use std::sync::LazyLock;
use std::time::{SystemTime, UNIX_EPOCH};

use fancy_regex::Regex;
use serde_json::{json, Value};

use super::{budget, held, permit_reason, project_makefile, re, real_path, TOKEN};
use l7r_base::escape::{enough, reasons_used};
use l7r_base::make::{invoked, POS};
use l7r_base::state::field;
use l7r_hooks::protocol::{Answer, Event, OnPass};
use l7r_os::log;
use l7r_os::session::Session;
use l7r_os::tool::ask;
use l7r_paths::guard_files::PLACES;
use l7r_text::regex::Lazy;
use l7r_tree_walk::tree::realpath;

// A command that starts a script: an interpreter, `source`, or a script file by its own path. Both patterns are asked of every Bash
// call, so neither holds a `\b` (GUARD_EDIT_OK: S2299 the same commands matched, built as one engine and not over a hundred).
static STARTS: Lazy = Lazy::new(could_start, || {
    re(&format!(
        r#"{POS}(?:["']?(?:[^\s;&|()'"]*/)?(?:python[\d.]*|perl|ruby|node|bash|sh|dash|zsh)["']?\s|(?:source|\.)\s|["']?[^\s;&|()'"]+\.(?:sh|py|pl|rb|js)(?:\W|$)|["']?(?:\./|/tmp/))"#
    ))
});
// A command that can write files it does not name: `sed -i` over any, since what lists them stands anywhere in the command; another
// writer whose words hold a variable or a `$(..)`, or that `xargs` or `find -exec` runs; a redirection into a variable; `find -delete`.
static UNNAMED: Lazy = Lazy::new(could_write, || {
    let tools = "(?:rm|mv|cp|tee|truncate|patch)";
    re(&format!(
        r#"(?:^|[\s;&|(/'"`])(?:sed\s(?:(?:'[^']*'|"[^"]*"|\\\n|[^\n;|&'"])*\s)?(?:-[a-zA-Z]*i|--in-place)|{tools}\s[^\n;|&]*[$`]|(?:xargs|-exec|-execdir)\s(?:[^\n;|&]*\s)?{tools}\s|-delete)|>\s*["']?\$"#
    ))
});
// PROCESS: NONE - how much a message shows, no process decision lies behind it.
// How many files a message names: a GUESS, enough for any edit seen.
const SHOWN: usize = 5;

// Where a command goes, and each path written whole in it or in its script.
static GOES: LazyLock<Regex> = LazyLock::new(|| re(r#"\bcd\s+["']?([^\s;&|()"']+)"#));
static WHOLE_PATH: LazyLock<Regex> = LazyLock::new(|| re(r"/[\w.@+/-]+"));
// The largest script read for the trees it names: CONVENTION, past any real one, as the tree walk's own bound is.
// PROCESS: NONE - a read's bound, no process decision lies behind it.
const SCRIPT_BYTES: u64 = 1 << 20;

// What [`STARTS`] needs in its text: an interpreter's name, a script's extension or place, or a `.` before a blank.
fn could_start(cmd: &str) -> bool {
    let words = [
        "python", "perl", "ruby", "node", "sh", "source", ".py", ".pl", ".rb", ".js", "./", "/tmp/",
    ];
    let sourced = |cmd: &str| {
        cmd.split('.')
            .skip(1)
            .any(|r| r.starts_with(char::is_whitespace))
    };
    words.iter().any(|w| cmd.contains(w)) || sourced(cmd)
}

// What [`UNNAMED`] needs in its text: a writer's name, `-delete`, or a redirection beside a variable.
fn could_write(cmd: &str) -> bool {
    let words = [
        "sed", "rm", "mv", "cp", "tee", "truncate", "patch", "-delete",
    ];
    words.iter().any(|w| cmd.contains(w)) || (cmd.contains('>') && cmd.contains('$'))
}

// The mark of one call, by its id.
fn mark(event: &Event) -> Option<PathBuf> {
    let id: String = field(&event.input, "tool_use_id")
        .chars()
        .filter(|c| c.is_ascii_alphanumeric() || *c == '_')
        .collect();
    (!id.is_empty()).then(|| std::env::temp_dir().join(format!("l7r-script-start-{id}")))
}

// The trees a command can write in, as far as it says: the one it starts in, each it moves into, and each that a path spelled in it or
// in a file it names (its script) lies in. A tree that nothing names is not looked at.
fn trees(cmd: &str, cwd: &Path) -> Vec<PathBuf> {
    let mut told = cmd.to_owned();
    for word in cmd.split_whitespace() {
        let file = cwd.join(word.trim_matches(['"', '\'', ';', ')']));
        if std::fs::metadata(&file).is_ok_and(|m| m.is_file() && m.len() <= SCRIPT_BYTES) {
            told.push('\n');
            told.push_str(&std::fs::read_to_string(&file).unwrap_or_default());
        }
    }
    let moves = GOES.captures_iter(cmd).map_while(Result::ok);
    let paths = WHOLE_PATH.find_iter(&told).map_while(Result::ok);
    let mut out: Vec<PathBuf> = Vec::new();
    for place in std::iter::once(cwd.to_owned())
        .chain(moves.filter_map(|c| c.get(1).map(|m| cwd.join(m.as_str()))))
        .chain(paths.map(|m| PathBuf::from(m.as_str())))
        // what lies in a repository's own directory is in no tree
        .filter(|p| !p.iter().any(|part| part == ".git"))
    {
        let real = realpath(&place);
        let tree = real.ancestors().find(|a| a.join(".git").exists());
        if let Some(tree) = tree.filter(|t| !out.iter().any(|o| o == t)) {
            out.push(tree.to_owned());
        }
    }
    out
}

// The files at the guards' places in `tree` that git finds changed, new or gone.
fn changed(tree: &Path) -> Vec<PathBuf> {
    let mut args = vec![
        "--no-optional-locks",
        "status",
        "--porcelain",
        "-uall",
        "--",
    ];
    args.extend(PLACES);
    ask(tree, "git", &args, "")
        .out
        .lines()
        .filter_map(|l| l.get(3..))
        .flat_map(|p| p.split(" -> "))
        .map(|p| tree.join(p))
        .collect()
}

// The files at the guards' places that the commits made in `tree` past `head` since `since` hold, but for a commit whose message gives
// the reason, as a hand-in's does. A commit that a merge brought was made before, and is none.
fn committed(tree: &Path, head: &str, since: SystemTime) -> Vec<PathBuf> {
    if head.is_empty() {
        return Vec::new();
    }
    let since = since.duration_since(UNIX_EPOCH).map_or(0, |d| d.as_secs());
    let range = format!("{head}..HEAD");
    let mut args = vec!["log", "--no-merges", "--no-renames", "--name-only"];
    args.extend(["--format=%x00%ct%x00%B%x00", &range, "--"]);
    args.extend(PLACES);
    let out = ask(tree, "git", &args, "").out;
    let parts: Vec<&str> = out.split('\0').skip(1).collect();
    parts
        .chunks_exact(3)
        .filter(|c| c[0].parse().is_ok_and(|at: u64| at >= since))
        .filter(|c| !reasons_used(c[1], TOKEN).iter().any(|why| enough(why)))
        .flat_map(|c| c[2].lines().filter(|l| !l.is_empty()))
        .map(|p| tree.join(p))
        .collect()
}

// How a tree stands before the command: its commit, and the guard files already gone from it.
fn standing(tree: &Path) -> Value {
    let gone: Vec<PathBuf> = changed(tree).into_iter().filter(|p| !p.exists()).collect();
    let head = ask(tree, "git", &["rev-parse", "HEAD"], "");
    let head = if head.code == 0 { head.out.trim() } else { "" };
    json!({"tree": tree, "head": head, "gone": gone})
}

// The guard files a command changed in the tree that stood as `was`: each written since the mark, or gone since it. One that stands as
// its commit has it, put back or brought by a merge or a checkout, is none.
fn left(was: &Value, since: SystemTime) -> Vec<String> {
    let tree = Path::new(field(was, "tree"));
    let gone: Vec<&str> = was["gone"]
        .as_array()
        .map_or_else(Vec::new, |g| g.iter().filter_map(Value::as_str).collect());
    let mut files = changed(tree);
    files.extend(committed(tree, field(was, "head"), since));
    let mut out: Vec<String> = files
        .into_iter()
        .filter(|p| {
            std::fs::metadata(p)
                .and_then(|m| m.modified())
                .map_or_else(|_| !gone.iter().any(|g| Path::new(g) == p), |at| at > since)
        })
        .map(|p| p.to_string_lossy().into_owned())
        .filter(|p| held(p))
        .collect();
    out.sort();
    out.dedup();
    out
}

// The message: past `SHOWN` files the rest are counted, with the command that lists them, unless their own lines are the shorter.
fn text(trees: &[&str], files: &[String]) -> String {
    let lines =
        |files: &[String]| -> Vec<String> { files.iter().map(|f| format!("  {f}")).collect() };
    let (first, rest) = files.split_at(files.len().min(SHOWN));
    let places = PLACES.join(" ");
    let mut pointer = vec![format!("  and {} more, among those of:", rest.len())];
    pointer.extend(
        trees
            .iter()
            .map(|t| format!("    git -C {t} status --short -uall -- {places}")),
    );
    let left = lines(rest);
    let shorter = left.join("\n").len() <= pointer.join("\n").len();
    let named = [lines(first), if shorter { left } else { pointer }].concat();
    format!(
        "GUARD FILES were changed by this command, with no reason given:\n\n{}\n\nFor each, put it back or state the reason now:  make guard-edit FILE=<the file> WHY=\"<reason: 2+ words, 8+ characters>\"\n\nNext time run that first, or end the command with  # GUARD_EDIT_OK: <reason>  (not for the Makefile or scripts/make/).",
        named.join("\n")
    )
}

// PROCESS: GUARD_EDIT_STATES_REASON.script_judged_after
// A Bash call: before it runs, the mark of one that starts a script or writes files it does not name, left once every guard has passed it:
// how each tree it can write in stands, and by its own time the start; after it, the guard files changed since. A call moved to the
// background is judged as it stands at the move.
pub(super) fn judge(event: &Event, session: &Session, at: f64) -> Vec<Answer> {
    let null = Value::Null;
    let cmd = field(event.input.get("tool_input").unwrap_or(&null), "command");
    let Some(file) = mark(event) else {
        return Vec::new();
    };
    if event.name == "PreToolUse" {
        if !STARTS.is_match(cmd) && !UNNAMED.is_match(cmd) {
            return Vec::new();
        }
        let trees = trees(cmd, Path::new(field(&event.input, "cwd")));
        let was: Vec<Value> = trees.iter().map(|t| standing(t)).collect();
        return vec![Answer::OnPass(OnPass {
            apply: |with| {
                let _ = std::fs::write(field(with, "mark"), with["was"].to_string());
            },
            with: json!({"mark": file, "was": was}),
        })];
    }
    let Ok(since) = std::fs::metadata(&file).and_then(|m| m.modified()) else {
        return Vec::new();
    };
    let was = std::fs::read_to_string(&file).unwrap_or_default();
    let was: Vec<Value> = serde_json::from_str(&was).unwrap_or_default();
    let _ = std::fs::remove_file(&file);
    let reasons = reasons_used(cmd, TOKEN);
    let reasoned = reasons.iter().any(|why| enough(why));
    // the switches and the budgets have make targets of their own, which write them for a reason those targets ask
    let made = !invoked(cmd).is_empty();
    let files: Vec<String> = was
        .iter()
        .flat_map(|w| left(w, since))
        .filter(|f| !(reasoned && !project_makefile(&real_path(f))))
        .filter(|f| !(made && (budget(f) || l7r_text::settings_dir::is_file(f, "switches.toml"))))
        .filter(|f| permit_reason(f, at).is_empty())
        .collect();
    if files.is_empty() {
        return Vec::new();
    }
    let trees: Vec<&str> = was
        .iter()
        .map(|w| field(w, "tree"))
        .filter(|t| files.iter().any(|f| Path::new(f).starts_with(t)))
        .collect();
    let shown = files.join(" ");
    log::fire(
        "guard-file",
        "blocked",
        &shown,
        "script-write",
        &event.input,
        session,
    );
    vec![Answer::Refuse(text(&trees, &files))]
}

#[cfg(test)]
mod tests;
