// `gate-write-hooks` (feature 385 T02, plan D13; ported from the shell of the same name, feature 449 T024): NO WRITE TO THE WORKING TREE
// WHILE THIS TREE'S OWN `make done` RUNS. A gate ends by checking that the tree did not move while it ran; a session voided two gates
// this way, the second an hour after the round arbiter named the slip (the GM, 2026-10-17: "a guard, not a reminder"). A change the gate
// does not see passes, asked of the gate's own `l7r-gate preflight --tree-check` (feature 405 T41). `GATE_WRITE_OK` with a reason is the
// escape. ANOTHER TREE'S COMMIT IS NOT THIS GATE'S (451 T307): a `git commit`, a `git add` or a record-writing make is held only
// where it runs in the gated tree (`stands_here`). EVERY GATED TREE IS JUDGED, wherever the session stands (451 T406, T430): a
// write is held by the tree its target lands in. (Feature 426 T10's refusal while `make cache-audit` ran left with that target, deleted by 449 T218: nothing runs it, so the
// branch watched for a process that cannot exist - removed by 449 T223.)
//
// Plan T024's decisions: (a) the guard and `own-make.sh`'s question in-process, by pid; (b) `preflight.py` is a phase-2 piece, asked by
// path, only while a gate runs.

use std::path::{Path, PathBuf};
use std::sync::LazyLock;
use std::time::Duration;

use fancy_regex::Regex;

use crate::guards::finished_run_hooks::runs::{realpath, Procs};
use crate::guards::make_only_hooks::interp;
use crate::protocol::{Answer, Event, Guard};
use crate::shared::escape::{escape_or_refuse, Escape};
use crate::shared::log;
use crate::shared::session::Session;
use crate::shared::state::field;
use crate::shared::tool::{ask, ask_gate_within};
use crate::shared::tree::program::{bound_literals, writes_computed};

// The guard.
pub const GUARD: Guard = Guard {
    name: "gate-write-hooks",
    events: &["PreToolUse"],
    matcher: "Bash|Edit|Write|NotebookEdit",
    decide,
};

const FILE_TOOLS: [&str; 3] = ["Edit", "Write", "NotebookEdit"];

// `git commit` or `git add` - the subcommand, past git's own options: `git notes add`, `git worktree add` and `git remote add`
// write no index or HEAD (451 T33, a HEAD false refusal found by its gate replay, measured 2026-11-20: the word anywhere in the
// segment - `git worktree add`, a Python `moved.add(` - refused them).
static GIT_WRITE: LazyLock<Regex> = LazyLock::new(|| {
    crate::shared::regex::build(
        r"(?:\A|(?<=[;&|]))[^;&|]*?\bgit(?:\s+(?:-[Cc]\s+\S+|-\S+))*\s+(commit|add)\b",
    )
    .unwrap_or_else(|e| unreachable!("{e}"))
});
// A function the program defines, by its name: `def name(`.
static OWN_DEF: LazyLock<Regex> = LazyLock::new(|| {
    crate::shared::regex::build(r"\bdef\s+([A-Za-z_]\w*)\s*\(")
        .unwrap_or_else(|e| unreachable!("{e}"))
});

// The program with every string literal handed to a function of its own blanked to `$` (451 T33, window#72 - round 2 of its
// plan review ruled the fail-closed count NOT LEGITIMATE, measured 2026-11-20: `edit("vegetation.html", ...)` writes
// `f"{R}/{rel}"`, another tree, and was refused for the literal where the shell stands). The function places the literal where
// the gate does not read, so it is a path not resolved and fails open, as an f-string's placeholder does - a literal holding `$`
// is no path to `program_names`. The `def`s and calls are found, and a call's arguments read to its closing parenthesis, on
// `masked`'s copy, so a `def` or a parenthesis inside a string or a comment is neither (window#220's `s.index("def
// brook_skirt(")` named a function and opened a call that blanked every literal after it); a span that never closes is
// blanked to the end, failing open. Make-only, fail-closed, still counts such a literal. A literal the function writes - as given
// or onto a module-level root, the shared reader's `bound_literals` - is kept, and `program_names` names it where the function
// writes it (467 T01, found by 451 T33's after8 replay: window#172's `def edit(p): open(p, 'w')` and its 45 literals in T93's 16
// commands, 11 of them writing into a clone's tree, ran unread under a running gate).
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
    let call = crate::shared::regex::build(&format!(r"(?<![\w.])(?:{})\s*\(", names.join("|")))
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

// GUARD_EDIT_OK: 461 T27 - a make task-add aimed into the lane's gated tree is held
// GUARD_EDIT_OK: 461 T80 - task-withdraw, queue-add, gm-reviewed and gm-escalated held as task-add is
// The make targets that write a tracked record, read by the one make detector (feature 451 D1 - its own pattern took any word after
// `make`, so `make land NOTE=tick` read as a tick). 461 T27: `task-add` writes the feature's `tasks.md` and
// `plan.md`, which the gate sees (measured 2026-11-27, `preflight --tree-check --would-write`: exit 1 for both), so one aimed into the
// lane's tree while its gate ran passed and voided it; held, as the others, only where the walk places it in a gated tree.
// 461 T80: the other targets that write a tracked spec file the gate sees (measured 2026-11-29, `--would-write` exit 1):
// `task-withdraw` (its stub out of `plan.md`), `queue-add` (`queue.txt`), `gm-reviewed` and `gm-escalated` (`gm-review.jsonl`).
// `make append` stays unseen on purpose (405 T41). 461 T191 (the same measurement): `download-add` (`research/to-download.md`)
// and `budget-change` (`docs/records/work-budget-changes.jsonl`), records outside `specs/`. 461 T236: `task-tag` writes the feature's
// `tasks.md` as `task-add` does.
// GUARD_EDIT_OK: 461 T236 - make task-tag held as task-add is
const MAKE_WRITE: [&str; 11] = [
    "record-checked",
    "tick",
    "accept",
    "task-add",
    "task-tag",
    "task-withdraw",
    "queue-add",
    "gm-reviewed",
    "gm-escalated",
    "download-add",
    "budget-change",
];

// 461 T191: the targets that write a tracked record only on a flag, a plain run a read - `feature-report WRITE=1`
// (`specs/<f>/report.md`; its recipe's `$(if $(WRITE),--write,)`, so any value not empty).
const MAKE_WRITE_ON_FLAG: [(&str, &str); 1] = [("feature-report", "WRITE")];

// Whether a segment running `target` gives its flag a value not empty, on make's command line or as a `VAR=` word before it
// (461 T191): read by the walk's segments, so a flag in another segment (`| grep WRITE=1`) is none.
fn flagged(event: &Event, cmd: &str, c: &Gate, target: &str, flag: &str) -> bool {
    let (here, home) = standing(event, c);
    crate::shared::tree::walk_judged(cmd, Some(&here), "", &home)
        .targets
        .iter()
        .filter(|t| crate::shared::make::targets(&t.head).contains(target))
        .any(|t| {
            // the head whole (the segment is cut at 120 characters), the segment for the `VAR=` words the head drops
            let head = crate::shared::shape::shlex(&t.head).unwrap_or_default();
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
}

// Every work tree where a `make done` runs (`own-make.sh`'s question, asked of every tree, 451 T406): the program by its name and
// its target as before, the tree by its cwd's work tree. WHY: the guard asked only of the tree its own process stood in, so `git -C
// <the gated clone> commit` sent from a session standing in a pool tree passed while the clone's gate ran (found by 451 T307, by
// reading). A directory in no work tree runs no gate.
fn gated(c: &Ctx) -> Vec<PathBuf> {
    let wanted = ["make --no-print-directory done", "make done"];
    let mut trees: Vec<PathBuf> = Vec::new();
    for p in c.procs.pids() {
        let raw = c.procs.read(p, "cmdline");
        let program = raw.split('\0').next().unwrap_or("");
        let name = program.rsplit('/').next().unwrap_or("");
        let is_make = ["make", "gmake"]
            .iter()
            .any(|m| name == *m || name.starts_with(&format!("{m} ")));
        let line = raw.replace('\0', " ");
        if !(is_make && wanted.iter().any(|w| line.contains(w))) {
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

// The escape's verdict: `Some(answers)` when it decides the call.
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

// The file's place in the tree `top`, where it is that tree's file: its NEAREST tree is `top` (463 T018). WHY: in the develop
// branch layout every tree stands nested in the main checkout (`<main>/.worktrees/<role>`), and a file of a nested tree is none of
// the outer tree's gate, which git never reads past the nested `.git`; the path's prefix alone took the coordinator's own edit for a
// write into the main checkout's gate.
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
// The question the gate itself asks: exit 0 when the change is one it does not see. A gate not built (489 T01, `tool::UNBUILT`)
// skips the check, as every hook's gate query does where nothing is compiled (the GM 2026-12-17: "skip the hook if it's not compiled").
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

// What a running gate refuses: a change it would see, judged in every gated tree by where it lands - a commit, an add or a
// record-writing make the walk places there (451 T406), an Edit or a Write of a file in it, a shell write the walk places in it
// (451 T430). WHY: an Edit or a shell write was judged in the hook process's tree alone, so a builder standing in its pool tree
// writing the clone while the clone's gate ran was not held (found by 451 T406, by reading). Only the tree the hook's process
// stands in fails closed (`stands_here`).
fn gate_refusal(event: &Event, c: &Gate) -> Option<String> {
    let tool = event.tool();
    if FILE_TOOLS.contains(&tool) {
        let file = file_of(event);
        // a file under the tree's `.git` is no file of the tree: the gate's snapshot never holds one (451 T307)
        let rel = relative_in(&c.top, file)
            .filter(|r| !r.is_empty() && r != ".git" && !r.starts_with(".git/"))?;
        let invisible = after_edit(event, file).is_some_and(|text| {
            let dir = crate::shared::tempdir::TempDir::new("gate-write");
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
    // GUARD_EDIT_OK: 451 T530 - a commit after its own write in one command was let through while the gate ran.
    // A commit the tree check calls unseen falls through to the command's own writes. WHY: the check reads the tree as it stands at
    // the hook, before the command runs, so `cat >> <file> <<'EOF' ... EOF` then `git add <file> && git commit` on the next line
    // read as a commit of nothing, and the guard returned there without judging the append - which reached the clone's HEAD while
    // its gate ran (2026-11-27 about 17:40Z). The pattern reads the whole text, heredoc bodies too: a body may be run (`bash
    // <<'EOF'`, `cat <<'EOF' | sh`, `cat > f.sh <<'EOF'; bash f.sh`), so a commit only in one is held, failing closed (451 T530's
    // round 2 ruled a strip unbounded). A commit the walk places is one however git is spelled (`"git" commit`), which `shell_write`
    // leaves to this check. GUARD_EDIT_OK: 451 T531 - a body whose reader is known not to run it (`cat` to a file nothing in the
    // command runs, a commit's `-F -` message) is blanked by `inert`'s closed method before the pattern reads the text.
    let commit = |head: &str, sub: &str| head == "git" && matches!(sub, "commit" | "add");
    if (GIT_WRITE.is_match(&inert::text_read(cmd)).unwrap_or(false)
        || placed(event, cmd, c, &commit))
        && stands_here(event, cmd, c, &commit)
        && !unseen(c, &["--quiet"])
    {
        return Some("a git commit or add of a change the gate sees (it moves HEAD, or what the gate compares against it)".to_owned());
    }
    if let Some(found) = crate::shared::make::invoked(cmd)
        .into_iter()
        .find(|t| {
            MAKE_WRITE.contains(&t.as_str())
                || MAKE_WRITE_ON_FLAG
                    .iter()
                    .find(|(m, _)| m == t)
                    .is_some_and(|(_, flag)| flagged(event, cmd, c, t, flag))
        })
        .filter(|_| stands_here(event, cmd, c, &|head, _| head == "make"))
    {
        return Some(format!("make {found} (it writes a tracked record)"));
    }
    shell_write(event, cmd, c)
}

// The command and, for git, its subcommand, of a walk target's segment: past `VAR=value` and the wrappers the walk reads past,
// `timeout` with its duration among them (451 T79: `timeout 60 make task-add` was refused as a shell write of `.`, 2026-11-21).
// It reads the target's `head`, not its `segment`, which the walk cuts at 120 characters (451 T90: a `make` behind more than that
// of `VAR=value` prefixes was refused as a shell write of `.`, measured 2026-11-21).
fn head_of(head: &str) -> (&str, &str) {
    // the command word past its wrappers and their options, by its name however spelled (451 T295)
    let all: Vec<&str> = head.split_whitespace().collect();
    let at = crate::shared::spelled::command_at(&all);
    let mut words = all.into_iter().skip(at);
    let head = crate::shared::spelled::name_of(words.next().unwrap_or(""));
    if head != "git" {
        return (head, "");
    }
    let mut sub = "";
    let mut skip = false;
    for w in words {
        if std::mem::take(&mut skip) {
            continue;
        }
        if w == "-C" || w == "-c" {
            skip = true;
        } else if !w.starts_with('-') {
            sub = w;
            break;
        }
    }
    (head, sub)
}

// Whether the walk places a command of this kind anywhere in the command (451 T530).
fn placed(event: &Event, cmd: &str, c: &Gate, kind: &dyn Fn(&str, &str) -> bool) -> bool {
    let (here, home) = standing(event, c);
    crate::shared::tree::walk_judged(cmd, Some(&here), "", &home)
        .targets
        .iter()
        .any(|t| {
            let (head, sub) = head_of(&t.head);
            kind(head, sub)
        })
}

// Where the command's shell stands as it starts (the event's `cwd`, else the tree the hook's process stands in) and the home.
fn standing(event: &Event, c: &Gate) -> (String, String) {
    let given = field(&event.input, "cwd");
    let here = if given.is_empty() {
        c.here.to_string_lossy().into_owned()
    } else {
        given.to_owned()
    };
    (here, std::env::var("HOME").unwrap_or_default())
}

// Does a command of this kind (its name and, for git, its subcommand) run in THE GATED TREE (451 T307)? WHY: the guard asked only
// whether the command line held a commit, an add or a record-writing make, wherever it ran - so on 2026-11-26 07:51 the session,
// standing in the clone while its gate ran, was refused `cd <a builder's worktree> && git add -u; git commit`, which moves that
// worktree's HEAD and index and nothing the clone's gate compares. Each such command is placed by the walk (its `cd`s, git's `-C`
// and a make's own, 451 T409); it is held where one stands in this tree, where the walk cannot say where one stands, and where the walk finds
// none at all (the pattern's match with no command placed: held as before). Those two fail closed in the tree the hook's process
// stands in alone: in another gated tree a command is held only where the walk places it there (451 T406), or a quoted `git commit`
// would be refused wherever any session's gate ran.
fn stands_here(event: &Event, cmd: &str, c: &Gate, kind: &dyn Fn(&str, &str) -> bool) -> bool {
    let (here, home) = standing(event, c);
    let top = realpath(&c.top);
    let walk = crate::shared::tree::walk_judged(cmd, Some(&here), "", &home);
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

// What a running gate refuses of a shell command's writes (451 T33; on 2026-11-20 a builder's `git apply` and `cp` of guard files
// under T34's `make land` put unfinished code under its gate, which failed static's cover): each write the walk places in this
// tree - a redirect, `tee`, `cp`, `mv`, `rm`, `sed -i`, a writing git subcommand - that the gate would see, asked of the same tree
// check an Edit is (the content unknown, so only a record the gate never reads clears). Left alone: `make` (its targets judged
// above), git's `push`, `tag` and `branch` (refs, not the tree), `mkdir`, `rmdir` and `touch` (no text git compares), a path the
// walk cannot resolve, `.git/`, and a path git ignores, which the gate's snapshot never holds. A Python program that can write
// (`py_c`'s judgment) is judged by the files its literals name, as make-only judges it for a guard file (`interp`): where it
// stands says nothing of where it writes. Only a literal that is a path where the shell stands counts (`program_names`'s
// `placed`): an f-string's placeholder, a glob, a URL or a literal joined onto a base the program computes is a path not
// resolved, which fails open (the round-3 replay's false refusals, measured 2026-11-20), and so does a literal handed to a
// function of the program's own (`own_args`), which make-only, fail-closed, still counts - but for one the function writes, as
// given or onto a root, named where it writes it (467 T01).
fn shell_write(event: &Event, cmd: &str, c: &Gate) -> Option<String> {
    let (here, home) = standing(event, c);
    let top = realpath(&c.top).to_string_lossy().into_owned();
    // the path's place in the tree when the gate would see a write of it: "" the tree itself
    let seen = |path: &str| -> Option<String> {
        let rel = if path == top {
            ""
        } else {
            path.strip_prefix(&format!("{top}/"))?
        };
        // a path of a tree nested in this one is that tree's (463 T018, `relative_in`)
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
    // a program run from a script file read too (467 T02)
    let walk = crate::shared::tree::walk_scripts(cmd, Some(&here), "", &home);
    walk.targets.iter().find_map(|t| {
        let (head, sub) = head_of(&t.head);
        // git's `commit` and `add` are judged above, by the tree check's own word, before the command's other writes (451 T530)
        if t.how == "read"
            || matches!(head, "make" | "mkdir" | "rmdir" | "touch")
            || matches!(sub, "push" | "tag" | "branch")
            || (head == "git" && matches!(sub, "commit" | "add"))
        {
            return None;
        }
        let rel = match t.program.as_deref() {
            Some(body) => {
                // asked once a program, and only when a literal names a directory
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

// Whether a Python literal, resolved, names a file the program could write: one that is there, or a name with an extension it would
// make - an open's mode (`'w'`), an encoding, a word of text resolve into the tree too, and are neither - and a directory only when
// the program writes a path it computes (`computed`, `shared::tree::program::writes_computed`), which can land under it (451 T118,
// found by T51 and measured 2026-11-21: a directory named beside no such write - `sys.path.insert(0, "scripts")`,
// `Path("specs").glob(...)` read, a `git log -- rust/guard` argv - was refused as its write on 2 of T93's commands, 3 of T33's
// fixtures and 13 of the script runs T51 reads (3 scripts), each only read or run; one beside it - `R = Path("research")`, `p = R / path`, `p.write_text(..)` - is
// window#170's and refusals#144's true write into the tree, refused as at HEAD).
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
                root: PathBuf::from("/proc"),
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
        "\u{1b}[1mBLOCKED (gate-write): {what} while this tree's `make done` runs.\u{1b}[0m\n\
A write during the run voids its verdict and costs a full gate rerun.\n\
Wait for it: `make verify-wait`, run_in_background, then make the change.\n\
(escape: GATE_WRITE_OK=\"<reason>\", two words or more)"
    ))]
}

mod inert;

#[cfg(test)]
mod tests;
