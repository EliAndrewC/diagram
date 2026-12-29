// PROCESS: GATE_PREFLIGHT_FIRST.write_held_while_gated
//
// `gate-write-hooks`: no write to a working tree while that tree's own `make done` runs. A gate ends by checking that
// its tree did not move while it ran, so a write during the run voids it and costs a full rerun.
//
// A write is held by the tree it lands in, wherever the session stands: an Edit or a Write by its file's tree, a
// commit, an add, a record-writing make or a shell write by where the walk places it. A change the gate does not see
// passes, asked of the gate's own `l7r-gate preflight --tree-check`, so that the guard and the gate cannot differ on
// what counts; a record-writing make alone is held without being asked about. The escape is `GATE_WRITE_OK` with a
// reason.

use std::path::{Path, PathBuf};
use std::sync::LazyLock;
use std::time::Duration;

use fancy_regex::Regex;

use crate::guards::make_only_hooks::interp;
use l7r_base::escape::{escape_or_refuse, Escape};
use l7r_base::state::field;
use l7r_guard_run_state::guards::finished_run_hooks::runs::Procs;
use l7r_hooks::protocol::{Answer, Event, Guard};
use l7r_os::log;
use l7r_os::session::Session;
use l7r_os::tool::{ask, ask_gate_within};
use l7r_tree_walk::tree::program::{bound_literals, writes_computed};
use l7r_tree_walk::tree::realpath;

pub const GUARD: Guard = Guard {
    name: "gate-write-hooks",
    events: &["PreToolUse"],
    matcher: "Bash|Edit|Write|NotebookEdit",
    decide,
};

const FILE_TOOLS: [&str; 3] = ["Edit", "Write", "NotebookEdit"];

// `git commit` or `git add`: the subcommand, past git's own options. The word alone would also take `git notes add`,
// `git worktree add`, `git remote add` and a Python `moved.add(`, which write no index and no HEAD.
static GIT_WRITE: LazyLock<Regex> = LazyLock::new(|| {
    l7r_text::regex::build(&format!(
        r"(?:\A|(?<=[;&|]))[^;&|]*?\bgit(?:\s+(?:(?:{})\s+\S+|-\S+))*\s+(commit|add)\b",
        l7r_text::spelled::GIT_VALUED.join("|")
    ))
    .unwrap_or_else(|e| unreachable!("{e}"))
});
static OWN_DEF: LazyLock<Regex> = LazyLock::new(|| {
    l7r_text::regex::build(r"\bdef\s+([A-Za-z_]\w*)\s*\(").unwrap_or_else(|e| unreachable!("{e}"))
});

// The program with every string literal handed to a function of its own blanked to `$`. Such a function may put the
// literal onto another tree (`edit("a.html", ...)` writing `f"{R}/{rel}"`), where this guard cannot follow it, so the
// literal is a path not resolved and fails open, as an f-string's placeholder does; `program_names` reads no literal
// holding `$` as a path. A literal the function writes as given or onto a module-level root (`bound_literals`) is kept,
// since there the place is known.
//
// The `def`s, the calls and each call's closing parenthesis are found on `masked`'s copy, so a `def` or a parenthesis
// inside a string or a comment is neither. A call that never closes is blanked to the end, failing open. The
// `make-only-hooks` guard, which fails closed, still counts every such literal.
fn own_args(body: &str) -> String {
    let kept = bound_literals(body);
    let mask = masked(body.as_bytes());
    // every byte replaced is a whole character's (a string's content, a comment), so the copy stays UTF-8
    let text = String::from_utf8(mask.clone()).unwrap_or_else(|e| unreachable!("{e}"));
    let names: Vec<&str> = OWN_DEF
        .captures_iter(&text)
        .map_while(Result::ok)
        .filter_map(|c| c.get(1).map(|m| m.as_str()))
        .collect();
    if names.is_empty() {
        return body.to_owned();
    }
    let call = l7r_text::regex::build(&format!(r"(?<![\w.])(?:{})\s*\(", names.join("|")))
        .unwrap_or_else(|e| unreachable!("{e}"));
    let mut out = body.as_bytes().to_vec();
    for m in call.find_iter(&text).map_while(Result::ok) {
        let mut depth = 1;
        for (i, (&b, o)) in mask.iter().zip(out.iter_mut()).enumerate().skip(m.end()) {
            match b {
                b'(' => depth += 1,
                b')' => depth -= 1,
                STRING if !kept.iter().any(|&(s, e)| (s..e).contains(&i)) => *o = b'$',
                _ => {}
            }
            if depth == 0 {
                break;
            }
        }
    }
    String::from_utf8(out).unwrap_or_else(|e| unreachable!("{e}"))
}

// `masked`'s mark on a byte of a string's content.
const STRING: u8 = 1;

// The program byte for byte with each string's content marked `STRING` and each comment blanked: quotes single, double and
// triple, a backslash's escape, and a single-quoted string the line ends before it closes.
fn masked(body: &[u8]) -> Vec<u8> {
    let mut out = body.to_vec();
    let mut i = 0;
    while let Some(&ch) = body.get(i) {
        match ch {
            b'#' => {
                while let Some(o) = out.get_mut(i).filter(|o| **o != b'\n') {
                    *o = b' ';
                    i += 1;
                }
            }
            q @ (b'\'' | b'"') => {
                let triple = body.get(i + 1..i + 3) == Some(&[q, q][..]);
                i += if triple { 3 } else { 1 };
                while let Some(&b) = body.get(i) {
                    let closes = b == q && (!triple || body.get(i + 1..i + 3) == Some(&[q, q][..]));
                    if closes || (!triple && b == b'\n') {
                        i += if closes && triple { 2 } else { 0 };
                        break;
                    }
                    let skip = if b == b'\\' { 2 } else { 1 };
                    for o in out.iter_mut().skip(i).take(skip) {
                        *o = STRING;
                    }
                    i += skip;
                }
            }
            _ => {}
        }
        i += 1;
    }
    out
}

// The make targets that write a tracked record. Each is held only where the walk places it in a gated tree, and without
// asking the tree check, though the gate does not see every such record (the active feature's `tasks.md`). `make
// append` is left out so that the claims round can add to its records while a gate runs: the gate does not see those.
const MAKE_WRITE: &[&str] = &[
    "record-checked",
    "tick",
    "accept",
    "task-add",
    "task-tag",
    "task-withdraw",
    "gm-reviewed",
    "download-add",
    "budget-change",
];

// The targets that write a tracked record only on a flag, a plain run being a read. The recipe takes any value that is
// not empty.
const MAKE_WRITE_ON_FLAG: [(&str, &str); 1] = [("feature-report", "WRITE")];

// Whether a segment running `target` gives its flag a value not empty, on make's command line or as a `VAR=` word
// before it. It is read by segment, so that a flag in another one (`| grep WRITE=1`) does not count.
fn flagged(here: &str, cmd: &str, target: &str, flag: &str) -> bool {
    l7r_tree_walk::tree::walk_judged(cmd, Some(here), "", &home())
        .targets
        .iter()
        .filter(|t| l7r_base::make::targets(&t.head).contains(target))
        .any(|t| {
            // The head is read because the segment is cut at 120 characters, the segment because the head drops the
            // `VAR=` words.
            let head = l7r_text::shape::shlex(&t.head).unwrap_or_default();
            let lead = t.segment.split_whitespace().map(str::to_owned);
            head.into_iter().chain(lead).any(|w| {
                w.strip_prefix(flag)
                    .and_then(|r| r.strip_prefix('='))
                    .is_some_and(|v| !v.is_empty())
            })
        })
}

// What one decision reads: the processes, and the tree the hook's own process stands in.
pub(crate) struct Ctx {
    pub procs: Procs,
    pub top: PathBuf,
}

// One tree where a gate runs, as a decision judges a command against it: `top` the gated tree, `here` the tree the hook's process
// stands in (where a command stands when its event names no `cwd`), `own` whether they are one.
struct Gate<'a> {
    top: PathBuf,
    here: &'a Path,
    own: bool,
    // the tree check's answer on the tree as it stands, asked once for all the commands a call judges
    quiet: std::cell::OnceCell<bool>,
}

// Whether `done` stands in `line` as a word of its own, neither within a longer one nor joined by a hyphen (`builder-done`). Searched for
// and not split out, since a session's command line can hold a whole brief and every call asks this of every program.
fn holds_done(line: &str) -> bool {
    let joined = |c: char| c.is_alphanumeric() || c == '-' || c == '_';
    line.match_indices("done").any(|(at, word)| {
        let after = &line[at + word.len()..];
        !line[..at].ends_with(joined) && !after.starts_with(joined)
    })
}

// Every work tree where a `make done` runs: the program is told by its name and its goals (never a
// variable's text, S1218), the tree by its cwd. Every
// tree is asked for, not only the one the hook's process stands in, because a command can write into another (`git -C
// <tree> commit`). A make in no work tree runs no gate.
fn gated(c: &Ctx) -> Vec<PathBuf> {
    let mut trees: Vec<PathBuf> = Vec::new();
    for p in c.procs.pids() {
        // the goals are read by patterns built anew in every call, so only of a program whose words hold the goal (`builder-done` is none)
        let line = c.procs.read(p, "cmdline");
        if !holds_done(&line) {
            continue;
        }
        let goals = l7r_base::make::running_goals(line.as_bytes());
        if !goals.is_some_and(|g| g.iter().any(|t| t == "done")) {
            continue;
        }
        let Some(tree) = c.procs.link(p, "cwd").map(|d| top_of(&realpath(&d))) else {
            continue;
        };
        if tree.join(".git").exists() && !trees.contains(&tree) {
            trees.push(tree);
        }
    }
    trees
}

// The answers where the escape decides the call, None where the command holds none.
fn escaped(event: &Event, session: &Session, cmd: &str) -> Option<Vec<Answer>> {
    match escape_or_refuse(cmd, "GATE_WRITE_OK") {
        Escape::Escaped(why) => {
            log::fire(
                "gate-write",
                "escaped",
                &why,
                "gate-write-ok",
                &event.input,
                session,
            );
            Some(Vec::new())
        }
        Escape::Refused(text) => {
            let shown: String = cmd.chars().take(200).collect();
            log::fire(
                "gate-write",
                "blocked",
                &shown,
                "GATE_WRITE_OK-no-reason",
                &event.input,
                session,
            );
            Some(vec![Answer::Refuse(text)])
        }
        Escape::None => None,
    }
}

// The file's place in the tree `top`, where `top` is the nearest tree above it. Trees stand nested in the main checkout
// (`<main>/.worktrees/<role>`), and a file of a nested tree is no part of the outer tree's gate, since git never reads
// past the nested `.git`; the path's prefix alone would count it.
fn relative_in(top: &Path, file: &str) -> Option<String> {
    let (file, top) = (realpath(Path::new(file)), realpath(top));
    let rel = file.strip_prefix(&top).ok()?;
    (top_of(&file) == top).then(|| rel.to_string_lossy().into_owned())
}

fn input_field<'a>(event: &'a Event, key: &str) -> &'a str {
    event.input.get("tool_input").map_or("", |t| field(t, key))
}

fn file_of(event: &Event) -> &str {
    Some(input_field(event, "file_path"))
        .filter(|f| !f.is_empty())
        .unwrap_or(input_field(event, "notebook_path"))
}

// PROCESS: `GATE_PREFLIGHT_FIRST.unseen_changes`
// The question the gate itself asks: true when the change is one it does not see. It is true as well where no gate is
// built (`tool::UNBUILT`): a hook never compiles one, and skips its check.
fn unseen(c: &Gate, extra: &[&str]) -> bool {
    let top = c.top.to_string_lossy();
    let gate_dir = ask(&c.top, "git", &["rev-parse", "--absolute-git-dir"], "").out;
    let snap = format!("{gate_dir}/gate-tree.json");
    let tool = c.top.join("scripts/gates/l7r-gate.sh");
    let mut args = vec![
        "preflight",
        "--root",
        top.as_ref(),
        "--tree-check",
        snap.as_str(),
    ];
    args.extend_from_slice(extra);
    let said = ask_gate_within(&c.top, &tool, &args, Duration::from_secs(20));
    said.ok() || said.unbuilt()
}

// The file's text as this edit would leave it, or None.
fn after_edit(event: &Event, file: &str) -> Option<String> {
    match event.tool() {
        "Write" => Some(input_field(event, "content").to_owned()),
        "Edit" => {
            let current = std::fs::read_to_string(file).ok()?;
            let (old, new) = (
                input_field(event, "old_string"),
                input_field(event, "new_string"),
            );
            let all = event
                .input
                .get("tool_input")
                .and_then(|t| t.get("replace_all"))
                .and_then(serde_json::Value::as_bool)
                .unwrap_or(false);
            Some(if all {
                current.replace(old, new)
            } else {
                current.replacen(old, new, 1)
            })
        }
        _ => None,
    }
}

// What a running gate refuses, judged in each gated tree by where the change lands: a commit, an add or a
// record-writing make, an Edit or a Write of a file, a shell write. Only the tree the hook's process stands in fails
// closed on a commit, an add or a make the walk cannot place (`stands_here`).
fn gate_refusal(event: &Event, c: &Gate) -> Option<String> {
    let tool = event.tool();
    if FILE_TOOLS.contains(&tool) {
        let file = file_of(event);
        // A file under the tree's `.git` is no file of the tree: the gate's snapshot never holds one.
        let rel = relative_in(&c.top, file)
            .filter(|r| !r.is_empty() && r != ".git" && !r.starts_with(".git/"))?;
        let invisible = after_edit(event, file).is_some_and(|text| {
            let dir = l7r_os::tempdir::TempDir::new("gate-write");
            let scratch = dir.join("after-edit");
            let wrote = std::fs::write(&scratch, text).is_ok();
            let said = wrote
                && unseen(
                    c,
                    &[
                        "--would-write",
                        &rel,
                        "--content",
                        &scratch.to_string_lossy(),
                    ],
                );
            said
        });
        return (!invisible).then(|| format!("an {tool} of {rel}"));
    }
    if tool != "Bash" {
        return None;
    }
    let cmd = input_field(event, "command");
    command_refusal(&standing(event, c), cmd, c, 0)
}

// How many programs deep a command a program runs is followed: a program that runs a program's command line, past any seen.
// PROCESS: GUESS
const PROGRAMS_DEEP: usize = 3;

// What a running gate refuses of a shell command started in `here`, or of a command a Python program in it runs, each judged as the
// shell's own, started where the program stands.
// PROCESS: GATE_PREFLIGHT_FIRST.write_held_while_gated
fn command_refusal(here: &str, cmd: &str, c: &Gate, depth: usize) -> Option<String> {
    shell_refusal(here, cmd, c).or_else(|| {
        let run = (depth < PROGRAMS_DEEP).then(|| interp::run_by_programs(cmd, here, "/"))?;
        run.iter()
            .find_map(|(line, at)| command_refusal(at, line, c, depth + 1))
    })
}

// What a running gate refuses of the command itself.
fn shell_refusal(here: &str, cmd: &str, c: &Gate) -> Option<String> {
    // A commit the tree check calls unseen falls through to the command's own writes. The check reads the tree as it
    // stands before the command runs, so `cat >> <file> <<'EOF' ... EOF` followed by `git add <file> && git commit`
    // looks like a commit of nothing, while the append itself is a change the gate sees.
    //
    // The pattern reads heredoc bodies too, since a body may be run (`bash <<'EOF'`, `cat > f.sh <<'EOF'; bash f.sh`);
    // only a body whose reader is known not to run it is blanked first ([`inert`]). `placed` adds the commits the
    // pattern misses, where git is spelled another way (`"git" commit`): `shell_write` leaves every commit to this
    // check.
    let commit = |head: &str, sub: &str| head == "git" && matches!(sub, "commit" | "add");
    if (GIT_WRITE.is_match(&inert::text_read(cmd)).unwrap_or(false) || placed(here, cmd, &commit))
        && stands_here(here, cmd, c, &commit)
        && !*c.quiet.get_or_init(|| unseen(c, &["--quiet"]))
    {
        return Some("a git commit or add of a change the gate sees (it moves HEAD, or what the gate compares against it)".to_owned());
    }
    if let Some(found) = l7r_base::make::invoked(cmd)
        .into_iter()
        .find(|t| {
            MAKE_WRITE.contains(&t.as_str())
                || MAKE_WRITE_ON_FLAG
                    .iter()
                    .find(|(m, _)| m == t)
                    .is_some_and(|(_, flag)| flagged(here, cmd, t, flag))
        })
        .filter(|_| stands_here(here, cmd, c, &|head, _| head == "make"))
    {
        return Some(format!("make {found} (it writes a tracked record)"));
    }
    shell_write(here, cmd, c)
}

// The command and, for git, its subcommand, of a walk target's segment, past `VAR=value` words and the wrappers the
// walk reads past, `timeout` with its duration among them. It takes the target's `head`, not its `segment`, which the
// walk cuts at 120 characters: a `make` behind a longer prefix would be lost, and refused as a shell write.
fn head_of(head: &str) -> (&str, &str) {
    let all: Vec<&str> = head.split_whitespace().collect();
    let at = l7r_text::spelled::command_at(&all);
    let mut words = all.into_iter().skip(at);
    let head = l7r_text::spelled::name_of(words.next().unwrap_or(""));
    if head != "git" {
        return (head, "");
    }
    let mut sub = "";
    let mut skip = false;
    for w in words {
        if std::mem::take(&mut skip) {
            continue;
        }
        if l7r_text::spelled::GIT_VALUED.contains(&w) {
            skip = true;
        } else if !w.starts_with('-') {
            sub = w;
            break;
        }
    }
    (head, sub)
}

// Whether the walk places a command of this kind anywhere in the command.
fn placed(here: &str, cmd: &str, kind: &dyn Fn(&str, &str) -> bool) -> bool {
    l7r_tree_walk::tree::walk_judged(cmd, Some(here), "", &home())
        .targets
        .iter()
        .any(|t| {
            let (head, sub) = head_of(&t.head);
            kind(head, sub)
        })
}

// Where the command's shell stands as it starts: the event's `cwd`, else the tree the hook's process stands in.
fn standing(event: &Event, c: &Gate) -> String {
    let given = field(&event.input, "cwd");
    if given.is_empty() {
        c.here.to_string_lossy().into_owned()
    } else {
        given.to_owned()
    }
}

fn home() -> String {
    std::env::var("HOME").unwrap_or_default()
}

// Whether a command of this kind (its name and, for git, its subcommand) runs in the gated tree: a commit in another
// tree moves that tree's HEAD and index, which this gate never compares. The walk places each such command by its
// `cd`s, git's `-C` and make's own. Where the walk cannot say where one stands, or finds none though the pattern
// matched, the command is held in the tree the hook's process stands in alone; held in every gated tree, a quoted `git
// commit` would be refused wherever any session's gate ran.
fn stands_here(here: &str, cmd: &str, c: &Gate, kind: &dyn Fn(&str, &str) -> bool) -> bool {
    let top = realpath(&c.top);
    let walk = l7r_tree_walk::tree::walk_judged(cmd, Some(here), "", &home());
    let mut placed = walk
        .targets
        .iter()
        .filter(|t| {
            let (head, sub) = head_of(&t.head);
            kind(head, sub)
        })
        .peekable();
    (c.own && placed.peek().is_none())
        || placed.any(|t| {
            t.path
                .as_deref()
                .map_or(c.own, |p| top_of(&realpath(Path::new(p))) == top)
        })
}

// What a running gate refuses of a shell command's writes: each write the walk places in this tree (a redirect, `tee`,
// `cp`, `mv`, `rm`, `sed -i`, a writing git subcommand) that the gate would see. The content the write leaves is
// unknown, so only a path whose every change the gate ignores is cleared.
//
// Left alone: `make`, its targets judged above; git's `push`, `tag` and `branch`, which write refs and not the tree;
// `mkdir`, `rmdir` and `touch`, which change no text git compares; a path the walk cannot resolve; `.git/`; and a path
// git ignores, which the gate's snapshot never holds.
//
// A Python program that can write is judged by the files its literals name, as `make-only-hooks` judges it for a guard
// file (`interp`): where it stands says nothing of where it writes. Only a literal that is a path where the shell
// stands counts. An f-string's placeholder, a glob, a URL, a literal joined onto a base the program computes and a
// literal handed to a function of the program's own (`own_args`) are paths not resolved, and fail open, or programs
// that write outside the tree would be refused for a word that is not where they write.
fn shell_write(here: &str, cmd: &str, c: &Gate) -> Option<String> {
    let top = realpath(&c.top).to_string_lossy().into_owned();
    // the path's place in the tree when the gate would see a write of it: "" the tree itself
    let seen = |path: &str| -> Option<String> {
        let rel = if path == top {
            ""
        } else {
            path.strip_prefix(&format!("{top}/"))?
        };
        // A path of a tree nested in this one is that tree's (`relative_in`).
        if rel == ".git"
            || rel.starts_with(".git/")
            || top_of(&realpath(Path::new(path))) != Path::new(&top)
        {
            return None;
        }
        let unseen_here = !rel.is_empty()
            && (ask(&c.top, "git", &["check-ignore", "-q", "--", rel], "").ok()
                || unseen(c, &["--would-write", rel]));
        (!unseen_here).then(|| rel.to_owned())
    };
    // A program run from a script file is read too, as one on stdin is.
    let walk = l7r_tree_walk::tree::walk_scripts(cmd, Some(here), "", &home());
    walk.targets.iter().find_map(|t| {
        let (head, sub) = head_of(&t.head);
        // Git's `commit` and `add` were judged before this, by the tree check's own word.
        if t.how == "read"
            || matches!(head, "make" | "mkdir" | "rmdir" | "touch")
            || matches!(sub, "push" | "tag" | "branch")
            || (head == "git" && matches!(sub, "commit" | "add"))
        {
            return None;
        }
        let rel = match t.program.as_deref() {
            Some(body) => {
                // Worked out once for each program, and only when a literal names a directory.
                let writes = std::cell::OnceCell::new();
                let computed = || *writes.get_or_init(|| writes_computed(body));
                let wanted =
                    |p: &str| file_named(p, &computed) && seen(p).is_some_and(|r| !r.is_empty());
                let named =
                    interp::program_names(&own_args(body), t.path.as_deref(), true, true, &wanted)?;
                seen(&named)?
            }
            None => seen(t.path.as_deref()?)?,
        };
        let shown = if rel.is_empty() { "." } else { rel.as_str() };
        Some(format!("a shell write of {shown} (`{}`)", t.segment))
    })
}

// Whether a Python literal, resolved, names a file the program could write: one that is there, or a name with an
// extension it would make. An open's mode (`'w'`), an encoding and a word of text resolve into the tree too, and are
// neither. A directory counts only when the program writes a path it computes (`computed`), which can land under it: `R
// = Path("research")`, `p = R / path`, `p.write_text(..)`. Beside no such write a directory is only read
// (`sys.path.insert(0, "scripts")`, `Path("specs").glob(...)`).
// PROCESS: HOOK_EVENTS_LOGGED.computed_write_counted
fn file_named(p: &str, computed: &dyn Fn() -> bool) -> bool {
    let path = Path::new(p);
    let named = p.rsplit('/').next().is_some_and(|n| n.contains('.')) || path.exists();
    named && (!path.is_dir() || computed())
}

// The working tree a directory stands in, or the directory itself outside one.
pub(crate) fn top_of(here: &Path) -> PathBuf {
    here.ancestors()
        .find(|d| d.join(".git").exists())
        .unwrap_or(here)
        .to_path_buf()
}

fn decide(event: &Event, session: &Session) -> Vec<Answer> {
    let here = std::env::current_dir().unwrap_or_default();
    let top = top_of(&here);
    judge(
        event,
        session,
        &Ctx {
            procs: Procs {
                root: l7r_text::env::opt(l7r_os::session::PROC_ENV)
                    .map_or_else(|| PathBuf::from("/proc"), PathBuf::from),
                mine: std::process::id(),
            },
            top,
        },
    )
}

pub(crate) fn judge(event: &Event, session: &Session, c: &Ctx) -> Vec<Answer> {
    let cmd = input_field(event, "command");
    let gates = gated(c);
    if gates.is_empty() {
        return Vec::new();
    }
    if let Some(answers) = escaped(event, session, cmd) {
        return answers;
    }
    let mine = top_of(&realpath(&c.top));
    let Some(what) = gates.into_iter().find_map(|top| {
        let own = top == mine;
        gate_refusal(
            event,
            &Gate {
                top,
                here: &c.top,
                own,
                quiet: std::cell::OnceCell::new(),
            },
        )
    }) else {
        return Vec::new();
    };
    log::fire(
        "gate-write",
        "blocked",
        &what,
        "write-during-gate",
        &event.input,
        session,
    );
    vec![Answer::Refuse(format!(
        "BLOCKED (gate-write): {what} while this tree's `make done` runs.\n\
A write during the run voids its verdict and costs a full gate rerun.\n\
Wait for it: `make verify-wait`, run_in_background, then make the change.\n\
(escape: GATE_WRITE_OK=\"<reason: 2+ words, 8+ characters>\")"
    ))]
}

mod inert;

#[cfg(test)]
mod tests;
