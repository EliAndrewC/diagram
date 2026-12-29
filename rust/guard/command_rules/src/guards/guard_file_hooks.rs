// PROCESS: GUARD_EDIT_STATES_REASON
// PROCESS: RECIPE_COMMENT_NEVER_RUNS
// `guard-file-hooks`: an edit of a file that is a guard is deliberate. It carries `GUARD_EDIT_OK` and a reason, or
// follows `make guard-edit` within the hour; the root Makefile and its pieces take only the second. A Read of a guard file says so
// before an edit is written, which costs less than a refused edit. A recipe comment that would run a command is refused
// in any Makefile, with no escape: that it runs is a fact of the shell, not a policy. A Bash call that starts a script is judged
// by the guard files it left changed (`after.rs`).

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};
use std::sync::LazyLock;
use std::time::{SystemTime, UNIX_EPOCH};

use fancy_regex::Regex;
use serde_json::Value;

use karo_base::escape::{edit_reason, edit_texts, edited_file, enough};
use karo_base::state::field;
use karo_hooks::protocol::{Answer, Event, Guard, Reply};
use karo_os::log;
use karo_os::session::Session;
use karo_os::tool::ask;
use karo_text::shape::executing_backticks;

mod after;
mod recipe;

pub const GUARD: Guard = Guard {
    name: "guard-file-hooks",
    events: &["PreToolUse", "PostToolUse", "PostToolUseFailure"],
    matcher: "Bash|Read|Edit|Write|NotebookEdit",
    decide,
};

const TOKEN: &str = "GUARD_EDIT_OK";
// PROCESS: GUARD_EDIT_STATES_REASON.permit_an_hour
// How long a `make guard-edit` reason stands.
const PERMIT_SECONDS: f64 = 3600.0;

fn re(pattern: &str) -> Regex {
    karo_text::regex::build(pattern).unwrap_or_else(|e| unreachable!("{e}"))
}

fn hit(pattern: &Regex, text: &str) -> bool {
    pattern.is_match(text).unwrap_or(false)
}

static RECIPE_COMMENT_OPENS: LazyLock<Regex> = LazyLock::new(|| re(r"^\t\s*@?\s*:"));
static RECIPE_COMMENT: LazyLock<Regex> = LazyLock::new(|| re(r#"^:\s+"((?:[^"\\]|\\.)*)("|\z)"#));
// A rule with its first command on the target's own line, up to that command.
static RECIPE_ON_THE_TARGET: LazyLock<Regex> =
    LazyLock::new(|| re(r"^[^\t\s#:=;][^#:=;]*::?[^#:=;]*;"));
static ONE_SHELL: LazyLock<Regex> = LazyLock::new(|| re(r"(?m)^\.ONESHELL\s*:"));
static UNESCAPED_SUBST: LazyLock<Regex> = LazyLock::new(|| re(r"(?<!\\)\$\$[({]"));

fn git_out(path: &str, arg: &str) -> String {
    let dir = Path::new(path);
    let at = if dir.is_dir() {
        dir
    } else {
        dir.parent().unwrap_or(Path::new("."))
    };
    let text = at.to_string_lossy();
    let shown = if text.is_empty() { "." } else { text.as_ref() };
    ask(Path::new("/"), "git", &["-C", shown, "rev-parse", arg], "")
        .out
        .trim()
        .to_owned()
}

// PROCESS: GUARD_EDIT_STATES_REASON.budget_by_its_targets
// The work budgets: a guard file `make guard-edit` refuses and a Read is not told of, since the budget targets are its
// only writers.
fn budget(path: &str) -> bool {
    karo_text::settings_dir::is_file(path, "work-budget.json")
        || karo_paths::guard_files::budgets(path)
}

// PROCESS: GUARD_EDIT_STATES_REASON.permit_an_hour
// The files `make guard-edit` grants: every file the hook holds by name (`named`) but the work budgets. It reads the
// hook's own list, because a second list that fell behind would refuse the very permit the hook's refusal names.
fn grantable(path: &str) -> bool {
    // `<clone>/context-cap:<agent id>` is no file but `make context-ok`'s permit for one agent past the context cap.
    let context_cap = path.rsplit_once("/context-cap:").is_some_and(|(_, aid)| {
        !aid.is_empty()
            && aid
                .chars()
                .all(|c| c.is_ascii_alphanumeric() || c == '-' || c == '_')
    });
    (named(path) && !budget(path)) || context_cap
}

// PROCESS: GUARD_EDIT_STATES_REASON.permit_an_hour
// `karo-guard permit grant <file> <reason>`, which `make guard-edit` runs: the reason stated once, outside the file, and
// honored for an hour.
#[must_use]
pub fn cli(args: &[String]) -> Reply {
    let [verb, file, reason] = args else {
        return Reply {
            stdout: String::new(),
            stderr: "usage: karo-guard permit grant <file> <reason>\n".to_owned(),
            code: 2,
        };
    };
    if verb != "grant" {
        return Reply {
            stdout: String::new(),
            stderr: "usage: karo-guard permit grant <file> <reason>\n".to_owned(),
            code: 2,
        };
    }
    let (real, at) = (
        real_path(file),
        now_from(karo_text::env::opt("KARO_PERMIT_NOW")),
    );
    let usage =
        "Usage: make guard-edit FILE=<guard file> WHY=\"<why this edit to a guard is legitimate>\"";
    let refuse = |stderr: String| Reply {
        stdout: String::new(),
        stderr,
        code: 2,
    };
    if !grantable(&real) {
        return refuse(format!(
            "make guard-edit: {real} is not a guard file, so its edits need no permit. {usage}\n"
        ));
    }
    if !enough(reason) {
        return refuse(format!(
            "make guard-edit: give a reason of two words and eight characters or more. {usage}\n"
        ));
    }
    // A file in no repository has no git directory to keep its permit in: git's answer is empty, and the store would be
    // written into the shell's own directory, where no reader looks. So it is refused, with what to do instead.
    let git_dir = git_out(&real, "--absolute-git-dir");
    if git_dir.is_empty() {
        return refuse(if held(&real) {
            format!("make guard-edit: {real} is in no repository, so a permit has nowhere to be kept: put GUARD_EDIT_OK and a reason (2+ words, 8+ characters) in the edit itself.\n")
        } else {
            format!("make guard-edit: {real} is in no repository and is scratch, not a guard file, so its edits need no permit.\n")
        });
    }
    let store = Path::new(&git_dir).join("karo-guard-permits.jsonl");
    let mut rows = live_rows(&store, at);
    rows.push(serde_json::json!({"file": real, "reason": reason, "at": at}));
    let text: String = rows
        .iter()
        .map(|r| format!("{r}\n"))
        .collect::<Vec<_>>()
        .concat();
    let _ = karo_os::file_swap::put(&store, text.as_bytes());
    let until = ask(
        Path::new("/"),
        "date",
        &["-d", &format!("@{:.0}", at + PERMIT_SECONDS), "+%H:%M"],
        "",
    )
    .out;
    // The grant of `make context-ok` is an agent past the context cap, not a file to edit, and says so.
    let stdout = match real.rsplit_once("/context-cap:") {
        Some((_, aid)) => format!(
            "context-ok: agent {aid} may pass the context cap until {} - {reason}\n",
            until.trim()
        ),
        None => format!(
            "guard-edit: {real} may be edited until {} - {reason}\n",
            until.trim()
        ),
    };
    Reply {
        stdout,
        stderr: String::new(),
        code: 0,
    }
}

// The permits still in force; a store that will not read holds none.
fn live_rows(store: &Path, at: f64) -> Vec<Value> {
    let text = std::fs::read_to_string(store).unwrap_or_default();
    let rows: Result<Vec<Value>, _> = text
        .lines()
        .filter(|l| !l.trim().is_empty())
        .map(serde_json::from_str)
        .collect();
    rows.unwrap_or_default()
        .into_iter()
        .filter(|r| at - r["at"].as_f64().unwrap_or(0.0) < PERMIT_SECONDS)
        .collect()
}

fn real_path(file: &str) -> String {
    std::fs::canonicalize(file)
        .map_or_else(|_| file.to_owned(), |p| p.to_string_lossy().into_owned())
}

// Whether `path` is the Makefile at the top of its checkout, or a piece of it (`scripts/make/<subject>.mk`).
pub(crate) fn project_makefile(path: &str) -> bool {
    karo_text::makefile::top_of(path).is_some_and(|top| top == git_out(path, "--show-toplevel"))
}

// PROCESS: GUARD_EDIT_STATES_REASON.told_on_read
// The text a Read of a guard file is told. None for a copy in scratch, whose edit passes.
pub(crate) fn read_context(path: &str) -> Option<&'static str> {
    // A Makefile below the top is told nothing, though an edit of it is held: the notice speaks of the project's.
    let makefile = karo_text::makefile::top_of(path).is_some();
    let makefile_below = makefile && !project_makefile(path);
    if !named(path) || budget(path) || makefile_below || !held(path) {
        return None;
    }
    Some(if path.ends_with("/tests/rolls.py") {
        "This is the ROSTER OF ROLLED HAMLETS, and it is a GUARD file: an edit to it is refused unless the edit itself contains `GUARD_EDIT_OK: <reason: 2+ words, 8+ characters>`. Before adding a row, read docs/process/TEST_COST_EARNED/: the gate rolls a map only for engine lines no other roll reaches. Pack the assertion onto a roll already made, make it a unit test, or move the test to tests/soak/ before you add a roll."
    } else if makefile {
        "This is the project's Makefile or a scripts/make/ file it includes, a GUARD file. It takes no GUARD_EDIT_OK comment: before editing it, run make guard-edit FILE=<this file> WHY=\"<a guard mended, added or loosened, and why: 2+ words, 8+ characters>\"; the reason goes in the commit message too."
    } else {
        "This is a GUARD file. An edit to it needs, in its own text, GUARD_EDIT_OK: <a guard mended, added or loosened, and why: 2+ words, 8+ characters>, or first make guard-edit FILE=<this file> WHY=\"<the same>\"."
    })
}

// The command the shell is handed from `lines[0]` on.
struct Command {
    text: String,
    // Where in `text` each of its lines begins.
    begins: Vec<usize>,
    // Whether it runs to the end of the Makefile's text.
    to_the_end: bool,
}

// The command from `lines[0]` on. Make hands over a line
// ending in an odd run of backslashes with the next, whose leading tab it takes off, and inside a double-quoted string
// the shell drops the backslash and the newline. Under `.ONESHELL` every line of a recipe goes to one shell.
fn shell_command(lines: &[&str], one_shell: bool) -> Command {
    let (mut text, mut begins) = (String::new(), Vec::new());
    for (i, line) in lines.iter().enumerate() {
        let line = line.strip_prefix('\t').filter(|_| i > 0).unwrap_or(line);
        begins.push(text.len());
        if continues(line) {
            text.push_str(&line[..line.len() - 1]);
            continue;
        }
        text.push_str(line);
        match lines.get(i + 1) {
            Some(next) if one_shell && next.starts_with('\t') => text.push('\n'),
            Some(_) => {
                return Command {
                    text,
                    begins,
                    to_the_end: false,
                };
            }
            None => {}
        }
    }
    Command {
        text,
        begins,
        to_the_end: true,
    }
}

// Whether make reads the next line as part of this one: it ends in an odd run of backslashes.
fn continues(line: &str) -> bool {
    line.bytes().rev().take_while(|b| *b == b'\\').count() % 2 == 1
}

// The string of the comment opening at `at`, its `:`, where the string would run something.
fn run_by(command: &Command, at: usize) -> Option<String> {
    let m = RECIPE_COMMENT.captures(&command.text[at..]).ok()??;
    let body = m.get(1).map_or("", |g| g.as_str());
    let closed = m.get(2).is_some_and(|g| !g.as_str().is_empty());
    let runs = (closed || command.to_the_end)
        && (!executing_backticks(body, true).is_empty() || hit(&UNESCAPED_SUBST, body));
    runs.then(|| body.to_owned())
}

// Where the commands of `lines[n]` begin in it, if a recipe's command opens there: past its tab, or past the `;` of a rule
// on one line. A line of a `define` is a recipe's with no tab too, since a recipe can use it whole. A line that carries on a recipe's command opens none; one that carries on anything else may, since an Edit's
// new text can begin inside a command.
fn opens_a_command(lines: &[&str], n: usize, one_shell: bool, defined: &[bool]) -> Option<usize> {
    let tabbed = lines[n].starts_with('\t');
    if !tabbed && !defined[n] {
        let rule = RECIPE_ON_THE_TARGET.find(lines[n]).ok().flatten();
        return rule.map(|m| m.end());
    }
    let carried = n > 0
        && (one_shell || continues(lines[n - 1]))
        && (lines[n - 1].starts_with('\t')
            || defined[n - 1]
            || hit(&RECIPE_ON_THE_TARGET, lines[n - 1]));
    (!carried).then_some(usize::from(tabbed))
}

// Whether each line stands in a `define`, between its opening line and its `endef`.
fn in_a_define(lines: &[&str]) -> Vec<bool> {
    let mut within = false;
    let stands = |line: &&str| match line.split_whitespace().find(|w| *w != "override") {
        Some("define") => {
            within = true;
            false
        }
        Some("endef") => {
            within = false;
            false
        }
        _ => within,
    };
    lines.iter().map(stands).collect()
}

// A recipe comment that would run something: the line it opens on as a refusal shows it (`<1-based line>: <the line>`),
// and its string's text, by which the same comment is known before and after an edit that moves it.
struct Hazard {
    shown: String,
    body: String,
}

// PROCESS: RECIPE_COMMENT_NEVER_RUNS.comment_runs_nothing
// PROCESS: RECIPE_COMMENT_NEVER_RUNS.safe_forms_pass
// PROCESS: RECIPE_COMMENT_NEVER_RUNS.tree_scanned
// Every `: "..."` recipe comment whose string would RUN something, wherever in its recipe it stands and whichever line
// the string closes on, in the order they stand, each once. A comment that opens its line is judged whatever the walk
// makes of the lines before it. A string the text ends inside is read as far as it goes, since an Edit's new text, judged
// alone where its file cannot be read, can stop before the closing quote. One its finished command leaves open is a
// syntax error to the shell, which runs none of it.
fn recipe_hazards(text: &str) -> Vec<Hazard> {
    let lines: Vec<&str> = text.split('\n').collect();
    let one_shell = hit(&ONE_SHELL, text);
    let defined = in_a_define(&lines);
    // Each string by the line and the column of its `:`, since both readings below can find one comment.
    let mut found = BTreeMap::new();
    for (n, line) in lines.iter().enumerate() {
        if let Ok(Some(opening)) = RECIPE_COMMENT_OPENS.find(line) {
            let at = opening.end() - 1;
            if let Some(body) = run_by(&shell_command(&lines[n..], one_shell), at) {
                found.insert((n, at), body);
            }
        }
        if let Some(from) = opens_a_command(&lines, n, one_shell, &defined) {
            let command = shell_command(&lines[n..], one_shell);
            let from = from.min(command.text.len());
            for at in recipe::colons(&command.text[from..]) {
                if let Some(body) = run_by(&command, from + at) {
                    let on = command.begins.partition_point(|b| *b <= from + at) - 1;
                    // The command holds each line after its first without the tab.
                    let tab = usize::from(on > 0 && lines[n + on].starts_with('\t'));
                    found.insert((n + on, from + at - command.begins[on] + tab), body);
                }
            }
        }
    }
    let told = |((n, _), body): ((usize, usize), String)| Hazard {
        shown: format!("{}: {}", n + 1, lines[n].trim()),
        body,
    };
    found.into_iter().map(told).collect()
}

// The lines a refusal shows for `hazards`, each once however many comments it holds.
fn shown(hazards: Vec<Hazard>) -> Vec<String> {
    let mut lines: Vec<String> = hazards.into_iter().map(|h| h.shown).collect();
    lines.dedup();
    lines
}

// PROCESS: RECIPE_COMMENT_NEVER_RUNS.comment_runs_nothing
// The recipe comments an Edit or a Write would leave to run something, as a refusal shows them. An Edit is made on the
// file's text first, since its new text can be a fragment inside a comment that opens outside it, and a comment that
// stood there word for word before the Edit is not its doing. Where the file cannot be read, or holds nothing the Edit
// replaces, its new text is judged alone.
fn hazards_left(input: &Value) -> Vec<String> {
    let made = std::fs::read_to_string(field(input, "file_path"))
        .ok()
        .filter(|_| input.get("content").is_none())
        .and_then(|disk| edited_file(input, &disk));
    let (before, after) = made.unwrap_or_else(|| (String::new(), edit_texts(input).1));
    let mut stood = recipe_hazards(&before);
    let mut left = recipe_hazards(&after);
    left.retain(|h| {
        let at = stood.iter().position(|s| s.body == h.body);
        at.map(|i| stood.swap_remove(i)).is_none()
    });
    shown(left)
}

// PROCESS: GUARD_EDIT_STATES_REASON.files_held
// Whether the file is one this guard holds: a guard file by its name, but not in scratch nor one of [`asked_at_hand_in`].
// `make_only_hooks` reads this for a write from the shell too, so the two hold the same files.
pub(crate) fn held(file: &str) -> bool {
    named(file) && !scratch(file) && !asked_at_hand_in(file)
}

// A guard's source, or the Makefile or a piece of it, in a builder's tree of the pool (`.worktrees/b6`, `.worktrees/light2`).
static BUILDERS_OWN: LazyLock<Regex> = LazyLock::new(|| {
    re(r"/\.worktrees/(?:b|light)\d+/(?:rust/guard/|Makefile$|scripts/make/[^/]+\.mk$)")
});

// PROCESS: GUARD_EDIT_STATES_REASON.builders_source_at_hand_in
// Whether the reason for an edit of this file is asked by `make builder-done` alone. A hook runs `develop`'s guards, so a guard's source in
// a builder's tree guards nothing before it lands, and the hand-in, the one way out of that tree, refuses it with no `GUARD=` reason. A
// recipe does act in the tree as soon as it is written, but a permit's reason held it back no longer than the next call (S2541); what a
// recipe comment would run is looked for at the edit and after a command (`after.rs`). The settings' hook entries, `scripts/hooks/` and the
// switches stay held.
fn asked_at_hand_in(file: &str) -> bool {
    file.starts_with('/')
        && hit(
            &BUILDERS_OWN,
            &karo_tree_walk::tree::realpath(Path::new(file)).to_string_lossy(),
        )
}

// A guard file by its name alone, wherever it stands.
pub(crate) use karo_paths::guard_files::named;

// The project's trees: the checkout with the trees nested in it, and the karo mount. `CLONE_MAIN` adds a test's own
// world.
const TREES: [&str; 2] = ["/karo", "/host-l7r-repo"];

// The main checkout, or a test's own.
pub(crate) fn main_checkout() -> String {
    karo_text::env::opt("CLONE_MAIN").unwrap_or_else(|| TREES[0].to_owned())
}

// PROCESS: GUARD_EDIT_STATES_REASON.scratch_free
// Whether a path is scratch, so that a guard file's name there is a fixture or a copy and no guard file. Its real path,
// links resolved so that a scratch link into a project tree is that tree's, lies under `/tmp` or `$TMPDIR` and in no
// project tree. A `$TMPDIR` of `/`, the home directory or a place holding it is no scratch of its own. A git worktree
// in scratch of a project repository is a project tree (`project_worktree`). The folder of scratch the sweep keeps in the
// repository's git directory is scratch too, since `/tmp/karo-check` and `/tmp/karo-pass` are links into it, and so is the external
// drive's, where a builder's copies of the repository stand.
//
// Every other place keeps the reading by name: `/Makefile`, where the walk puts a path it cannot place
// (`$UNSET/Makefile`), and `~/.claude/settings.json`, which registers the user's own hooks.
pub(crate) fn scratch(file: &str) -> bool {
    use karo_tree_walk::tree::realpath;
    if !file.starts_with('/') {
        return false;
    }
    let real = realpath(Path::new(file));
    let home = karo_text::env::var("HOME");
    let temp = karo_text::env::opt("TMPDIR")
        .filter(|t| t.starts_with('/'))
        .map(|t| realpath(Path::new(&t)))
        .filter(|t| t.as_path() != Path::new("/") && !Path::new(&home).starts_with(t));
    let trees: Vec<PathBuf> = TREES
        .iter()
        .map(|t| (*t).to_owned())
        .chain(karo_text::env::opt("CLONE_MAIN").filter(|t| t.starts_with('/')))
        .map(|t| realpath(Path::new(&t)))
        .collect();
    let kept = real.ancestors().find(|a| a.ends_with(".git/karo-tmp-kept"));
    if let Some(root) = kept.or_else(|| karo_lane_facts::builds_outside::scratch_over(&real)) {
        return !project_worktree(&real, root, &trees);
    }
    let mut roots = std::iter::once(realpath(Path::new("/tmp"))).chain(temp);
    roots.find(|r| real.starts_with(r)).is_some_and(|root| {
        !trees.iter().any(|t| real.starts_with(t)) && !project_worktree(&real, &root, &trees)
    })
}

// PROCESS: GUARD_EDIT_STATES_REASON.scratch_free
// Whether a scratch path lies in a git worktree of a project repository: its commits reach that repository, so it is a
// project tree. The nearest `.git` at or under the scratch root is found, and the layout resolver
// (`layout::common_dir`) reads its common git directory from the files. A `.git` that is a directory is a repository of
// scratch's own; one that is a file leads through its `gitdir:` and `commondir`, so a pointer into a project is held
// where it points.
fn project_worktree(real: &Path, root: &Path, trees: &[PathBuf]) -> bool {
    let Some(top) = real
        .ancestors()
        .take_while(|a| a.starts_with(root))
        .find(|a| a.join(".git").exists())
    else {
        return false;
    };
    karo_text::layout::common_dir(top).is_some_and(|common| {
        let common = karo_tree_walk::tree::realpath(&common);
        trees.iter().any(|t| common.starts_with(t))
    })
}

// The time a permit is granted and judged at: `env`, a test's own setting of `KARO_PERMIT_NOW`, else the clock.
fn now_from(env: Option<String>) -> f64 {
    let seam = env.and_then(|n| n.parse().ok());
    let clock = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_or(0.0, |d| d.as_secs_f64());
    seam.unwrap_or(clock)
}

// PROCESS: GUARD_EDIT_STATES_REASON.permit_an_hour
// The reason of a live `make guard-edit` permit for this file, or "".
pub(crate) fn permit_reason(file: &str, at: f64) -> String {
    let real = std::fs::canonicalize(file)
        .map_or_else(|_| file.to_owned(), |p| p.to_string_lossy().into_owned());
    let store = git_out(&real, "--absolute-git-dir");
    if store.is_empty() {
        return String::new();
    }
    let text = std::fs::read_to_string(Path::new(&store).join("karo-guard-permits.jsonl"))
        .unwrap_or_default();
    let rows: Result<Vec<Value>, _> = text
        .lines()
        .filter(|l| !l.trim().is_empty())
        .map(serde_json::from_str)
        .collect();
    let live = |r: &&Value| {
        at - r.get("at").and_then(Value::as_f64).unwrap_or(0.0) < PERMIT_SECONDS
            && field(r, "file") == real
    };
    rows.unwrap_or_default()
        .iter()
        .rev()
        .find(live)
        .map_or_else(String::new, |r| field(r, "reason").to_owned())
}

// Whether a permit stands now for this file.
pub(crate) fn permitted(file: &str) -> bool {
    !permit_reason(file, now_from(karo_text::env::opt("KARO_PERMIT_NOW"))).is_empty()
}

// PROCESS: GUARD_EDIT_STATES_REASON.makefile_permit_only
// Whether this edit adds a marker to the file.
fn adds_marker(input: &Value) -> bool {
    let (old, new) = edit_texts(input);
    new.matches(TOKEN).count() > old.matches(TOKEN).count()
}

const MARKER_NO_REASON: &str = "BLOCKED: GUARD_EDIT_OK with no reason given.

The GM reads the reason in the diff; write it as (at least two words and eight characters):

    # GUARD_EDIT_OK: <why this edit to a guard is legitimate>";

// PROCESS: GUARD_EDIT_STATES_REASON.makefile_permit_only
const MAKEFILE_MARKER: &str =
    "BLOCKED: this edit adds a GUARD_EDIT_OK comment to the Makefile or a scripts/make/ file, which take none.

Take the marker out of the text and run this first, then make the same edit:

    make guard-edit FILE=<this file> WHY=\"<why this edit is legitimate>\"

Put the reason in the commit message too.";

// PROCESS: RECIPE_COMMENT_NEVER_RUNS.no_escape
// `did` is what put it there: `BLOCKED: this edit puts`, or what a command that has run did.
fn hazard_text(did: &str, file: &str, found: &[String]) -> String {
    format!(
        "{did} a COMMAND SUBSTITUTION inside a recipe comment of {file}:\n\n{}\n\nA `: \"...\"` recipe comment is a shell string, and a backtick or a $$( inside it RUNS.\nWrite the name without backticks, or escape them (\\` and \\$$( are literal), or use single quotes.\nThere is no escape token for this. (rust/guard/command_rules/src/guards/guard_file_hooks.rs)",
        found.join("\n")
    )
}

// PROCESS: GUARD_EDIT_STATES_REASON.budget_by_its_targets
// The work budgets take no permit: `make guard-edit` refuses them, and their writers are the budget targets.
fn budget_text(file: &str) -> String {
    format!(
        "BLOCKED: {file} is the work budgets, written only by the budget targets - not by an edit, and `make guard-edit` refuses it.

Change a budgeted stage's figure with the GM's own words:

    make budget-change PHASE=<stage> TO=<ops per thing> WORDS=\"<the GM's words>\"

(a stage's FIRST budget is `make budget-set`, the whole roll's `make budget-program`, a rebuilt stage's acceptance `make budget-accept`;
`make help` lists their arguments). The words are checked against the session.

(rust/guard/command_rules/src/guards/guard_file_hooks.rs)"
    )
}

fn no_marker_text(file: &str) -> String {
    if budget(file) {
        return budget_text(file);
    }
    let marker = if project_makefile(&real_path(file)) {
        "."
    } else {
        ", or put a new GUARD_EDIT_OK in the edit
with such a reason."
    };
    format!(
        "BLOCKED: {file} is a GUARD, not ordinary source.

If the edit is legitimate (a guard mended or added, not one stopped from blocking something you want), run

    make guard-edit FILE={file} WHY=\"<why this edit is legitimate: 2+ words, 8+ characters>\"

and make the same edit again{marker} Put the reason in the commit message too."
    )
}

fn decide(event: &Event, session: &Session) -> Vec<Answer> {
    judge(
        event,
        session,
        now_from(karo_text::env::opt("KARO_PERMIT_NOW")),
    )
}

pub(crate) fn judge(event: &Event, session: &Session, at: f64) -> Vec<Answer> {
    if event.tool() == "Bash" {
        return after::judge(event, session, at);
    }
    if event.name != "PreToolUse" {
        return Vec::new();
    }
    let null = Value::Null;
    let input = event.input.get("tool_input").unwrap_or(&null);
    let file = field(input, "file_path");
    let shown: String = file.chars().take(200).collect();
    if event.tool() == "Read" {
        return read_context(file).map_or_else(Vec::new, |context| {
            log::fire(
                "guard-file",
                "reminded",
                &shown,
                "read-reminder",
                &event.input,
                session,
            );
            vec![Answer::Notice(context.to_owned())]
        });
    }
    let record = |what: &str, detail: &str, rule: &str| {
        log::fire("guard-file", what, detail, rule, &event.input, session);
    };
    let refuse = |rule: &str, text: String| {
        record("blocked", file, rule);
        vec![Answer::Refuse(text)]
    };
    // PROCESS: RECIPE_COMMENT_NEVER_RUNS.comment_runs_nothing
    // PROCESS: RECIPE_COMMENT_NEVER_RUNS.no_escape
    if file.ends_with("/Makefile") || Path::new(file).extension().is_some_and(|e| e == "mk") {
        let found = hazards_left(input);
        if !found.is_empty() {
            return refuse(
                "recipe-comment-substitution",
                hazard_text("BLOCKED: this edit puts", file, &found),
            );
        }
    }
    // PROCESS: GUARD_EDIT_STATES_REASON.makefile_permit_only
    // asked in a builder's tree too, where the file is not held: a marker is kept out of it, whoever asks the reason
    if !scratch(file) && project_makefile(&real_path(file)) && adds_marker(input) {
        return refuse("makefile-marker", MAKEFILE_MARKER.to_owned());
    }
    if !held(file) {
        return Vec::new();
    }
    // PROCESS: GUARD_EDIT_STATES_REASON.reason_stated
    if let Some(why) = edit_reason(input, TOKEN) {
        if !enough(&why) {
            return refuse("GUARD_EDIT_OK-no-reason", MARKER_NO_REASON.to_owned());
        }
        record("escaped", &why, "guard-edit-ok");
        return Vec::new();
    }
    let permit = permit_reason(file, at);
    if !permit.is_empty() {
        record("escaped", &permit, "guard-permit");
        return Vec::new();
    }
    // PROCESS: GUARD_EDIT_STATES_REASON.reason_stated
    refuse("no-marker", no_marker_text(file))
}

#[cfg(test)]
mod tests;
