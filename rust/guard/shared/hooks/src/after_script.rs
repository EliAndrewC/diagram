// What a script, or a write whose files the command does not name, changed, looked at once it has run. A guard that reads a command's
// words before it runs cannot follow every path a program builds (one read from a file, or kept in a list that a loop builds); a shell,
// Perl or Node script file it does not read at all; and a `sed -i` whose files a search lists, in a variable or through `xargs`, names
// none of them, as an archive unpacked or a patch applied does not. So such a command leaves a mark before it runs, and git is asked after it which files stand changed: each written or
// deleted since the mark (by the file's own change time too, since an archive gives its files their old dates), committed by the command or not. Which of them are held, and what is said, is each guard's own.

use std::os::unix::fs::MetadataExt;
use std::path::{Path, PathBuf};
use std::sync::LazyLock;
use std::time::{Duration, SystemTime, UNIX_EPOCH};

use fancy_regex::Regex;
use serde_json::{json, Value};

use crate::guards::conflict_marker_hooks::LEADING;
use crate::protocol::{Answer, Event, OnPass};
use karo_base::escape::{enough, reasons_used};
use karo_base::make::POS;
use karo_base::state::field;
use karo_os::tool::ask;
use karo_text::regex::Lazy;
use karo_text::spelled::{command_at, name_of};
use karo_tree_walk::tree::realpath;
use karo_tree_walk::tree::written::git_args;

fn re(pattern: &str) -> Regex {
    karo_text::regex::build(pattern).unwrap_or_else(|e| unreachable!("{e}"))
}

// One guard's look.
pub struct Look<'a> {
    // Its name in the mark, so that the looks at one call do not take each other's.
    pub name: &'a str,
    // The places in a tree it asks git about; none for the whole tree.
    pub places: &'a [&'a str],
    // The reason token that frees a commit the command made, by its message; None where commits are not looked at.
    pub token: Option<&'a str>,
}

// The files of one tree that a command changed.
pub struct Changed {
    pub tree: String,
    pub files: Vec<String>,
}

// A command that starts a script: an interpreter, `source`, or a script file by its own path. Both patterns are asked of every Bash
// call, so neither holds a `\b` (GUARD_EDIT_OK: S2299 the same commands matched, built as one engine and not over a hundred).
static STARTS: Lazy = Lazy::new(could_start, || {
    re(&format!(
        r#"{POS}(?:["']?(?:[^\s;&|()'"=]*/)?(?:python[\d.]*|perl|ruby|node|bash|sh|dash|zsh)["']?\s|(?:source|\.)\s|["']?[^\s;&|()'"=]+\.(?:sh|py|pl|rb|js)(?:\W|$)|["']?(?:\./|/tmp/))"#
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

// Whether a command starts a script or writes files it does not name, so that what it changed is looked at after it.
#[must_use]
pub fn unread(cmd: &str) -> bool {
    STARTS.is_match(cmd) || UNNAMED.is_match(cmd) || lays(cmd)
}

// Whether a command applies a patch, by git or by `patch` itself, or unpacks an archive: the files are named there and not in its words.
fn lays(cmd: &str) -> bool {
    let words = ["patch", "git", "tar", "unzip", "cpio", "7z"];
    words.iter().any(|w| cmd.contains(w))
        && cmd.split([';', '&', '|', '\n', '(', ')', '`']).any(|part| {
            let words: Vec<&str> = part.split_whitespace().collect();
            let mut at = command_at(&words);
            while words.get(at).is_some_and(|w| LEADING.contains(w)) {
                at += 1 + command_at(&words[at + 1..]);
            }
            let Some((tool, args)) = words.get(at..).and_then(<[&str]>::split_first) else {
                return false;
            };
            // an option by its letter, alone or in a cluster; `tar`'s first word is one with no dash too
            let has = |c: char, bare: bool| {
                args.iter().enumerate().any(|(k, a)| {
                    let dashed = a.starts_with('-') && !a.starts_with("--");
                    (dashed || (bare && k == 0 && !a.starts_with('-'))) && a.contains(c)
                })
            };
            match name_of(tool) {
                "patch" | "unzip" => true,
                "git" => git_args(part).is_some_and(|(sub, _)| sub == "apply" || sub == "am"),
                "tar" | "bsdtar" => {
                    has('x', true) || args.iter().any(|a| ["--extract", "--get"].contains(a))
                }
                "cpio" => has('i', false) || args.contains(&"--extract"),
                "7z" | "7za" => args.first().is_some_and(|a| ["x", "e"].contains(a)),
                _ => false,
            }
        })
}

// The mark of one call for the look `name`, by the call's id.
fn mark(event: &Event, name: &str) -> Option<PathBuf> {
    let id: String = field(&event.input, "tool_use_id")
        .chars()
        .filter(|c| c.is_ascii_alphanumeric() || *c == '_')
        .collect();
    (!id.is_empty()).then(|| std::env::temp_dir().join(format!("karo-script-start-{id}-{name}")))
}

// What a command says: its own words, and the text of each file it names (its script).
#[must_use]
pub fn said(cmd: &str, cwd: &Path) -> String {
    let mut told = cmd.to_owned();
    for word in cmd.split_whitespace() {
        let file = cwd.join(word.trim_matches(['"', '\'', ';', ')']));
        if std::fs::metadata(&file).is_ok_and(|m| m.is_file() && m.len() <= SCRIPT_BYTES) {
            told.push('\n');
            told.push_str(&std::fs::read_to_string(&file).unwrap_or_default());
        }
    }
    told
}

// The trees a command can write in, as far as it says: the one it starts in, each it moves into, and each that a path spelled in it or
// in a file it names lies in. A tree that nothing names is not looked at.
#[must_use]
pub fn trees(cmd: &str, cwd: &Path) -> Vec<PathBuf> {
    let told = said(cmd, cwd);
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

// The files at `places` in `tree` that git finds changed or gone, the new ones with them where `untracked` asks.
fn changed(tree: &Path, places: &[&str], untracked: &str) -> Vec<PathBuf> {
    let mut args = vec![
        "--no-optional-locks",
        "status",
        "--porcelain",
        untracked,
        "--",
    ];
    args.extend(places);
    ask(tree, "git", &args, "")
        .out
        .lines()
        .filter_map(|l| l.get(3..))
        .flat_map(|p| p.split(" -> "))
        .map(|p| tree.join(p))
        .collect()
}

// The files at the look's places that the commits made in `tree` past `head` since `since` hold, but for a commit whose message gives
// the reason, as a hand-in's does. A commit that a merge brought was made before, and is none.
fn committed(tree: &Path, head: &str, since: SystemTime, look: &Look) -> Vec<PathBuf> {
    let Some(token) = look.token.filter(|_| !head.is_empty()) else {
        return Vec::new();
    };
    let since = since.duration_since(UNIX_EPOCH).map_or(0, |d| d.as_secs());
    let range = format!("{head}..HEAD");
    let mut args = vec!["log", "--no-merges", "--no-renames", "--name-only"];
    args.extend(["--format=%x00%ct%x00%B%x00", &range, "--"]);
    args.extend(look.places);
    let out = ask(tree, "git", &args, "").out;
    let parts: Vec<&str> = out.split('\0').skip(1).collect();
    parts
        .chunks_exact(3)
        .filter(|c| c[0].parse().is_ok_and(|at: u64| at >= since))
        .filter(|c| !reasons_used(c[1], token).iter().any(|why| enough(why)))
        .flat_map(|c| c[2].lines().filter(|l| !l.is_empty()))
        .map(|p| tree.join(p))
        .collect()
}

// How a tree stands before the command: its commit, and the files already gone from it, which only a file git holds can be.
fn standing(tree: &Path, look: &Look) -> Value {
    let gone: Vec<PathBuf> = changed(tree, look.places, "--untracked-files=no")
        .into_iter()
        .filter(|p| !p.exists())
        .collect();
    let head = ask(tree, "git", &["rev-parse", "HEAD"], "");
    let head = if head.code == 0 { head.out.trim() } else { "" };
    json!({"tree": tree, "head": head, "gone": gone})
}

// When a file was last written, renamed or put in its place, whatever date it was given.
fn stood(file: &std::fs::Metadata) -> SystemTime {
    let secs = u64::try_from(file.ctime()).unwrap_or_default();
    let nanos = u32::try_from(file.ctime_nsec()).unwrap_or_default();
    UNIX_EPOCH + Duration::new(secs, nanos)
}

// The files a command changed in the tree that stood as `was`: each written since the mark, or gone since it. One that stands as
// its commit has it, put back or brought by a merge or a checkout, is none.
fn left(was: &Value, since: SystemTime, look: &Look) -> Changed {
    let tree = Path::new(field(was, "tree"));
    let gone: Vec<&str> = was["gone"]
        .as_array()
        .map_or_else(Vec::new, |g| g.iter().filter_map(Value::as_str).collect());
    let mut all = changed(tree, look.places, "--untracked-files=all");
    all.extend(committed(tree, field(was, "head"), since, look));
    // git is asked between any write before the command and the mark, so a file put in place in the mark's own tick is the command's
    let written =
        |m: &std::fs::Metadata| m.modified().is_ok_and(|at| at > since) || stood(m) >= since;
    let mut files: Vec<String> = all
        .into_iter()
        .filter(|p| {
            std::fs::metadata(p)
                .map_or_else(|_| !gone.iter().any(|g| Path::new(g) == p), |m| written(&m))
        })
        .map(|p| p.to_string_lossy().into_owned())
        .collect();
    files.sort();
    files.dedup();
    Changed {
        tree: tree.to_string_lossy().into_owned(),
        files,
    }
}

impl Look<'_> {
    // Before the command: its mark, how each of `trees` stands and by its own time the start, left once every guard has passed the call.
    #[must_use]
    pub fn before(&self, event: &Event, trees: &[PathBuf]) -> Vec<Answer> {
        let Some(file) = mark(event, self.name) else {
            return Vec::new();
        };
        let was: Vec<Value> = trees.iter().map(|t| standing(t, self)).collect();
        vec![Answer::OnPass(OnPass {
            apply: |with| {
                let _ = std::fs::write(field(with, "mark"), with["was"].to_string());
            },
            with: json!({"mark": file, "was": was}),
        })]
    }

    // After it: what changed in each tree marked, and the mark taken away. A call moved to the background is judged as it stands at
    // the move.
    #[must_use]
    pub fn after(&self, event: &Event) -> Vec<Changed> {
        let marked = mark(event, self.name).and_then(|file| {
            let since = std::fs::metadata(&file).and_then(|m| m.modified()).ok()?;
            Some((file, since))
        });
        let Some((file, since)) = marked else {
            return Vec::new();
        };
        let was = std::fs::read_to_string(&file).unwrap_or_default();
        let was: Vec<Value> = serde_json::from_str(&was).unwrap_or_default();
        let _ = std::fs::remove_file(&file);
        was.iter().map(|w| left(w, since, self)).collect()
    }
}

#[cfg(test)]
mod tests;
