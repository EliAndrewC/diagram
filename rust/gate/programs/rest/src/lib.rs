// The gate's program for every verb that no other area's program takes, `karo-gate-rest`: the verbs of [`VERBS`], which
// `scripts/gates/karo-gate.sh` hands to it. `karo-gate` answers the same verbs, through [`dispatch`].

use std::fmt::Write as _;
use std::path::{Path, PathBuf};

pub use karo_gate_arbiter::{arbiter, checks_door};
pub use karo_gate_author as author;
pub use karo_gate_checks::checks;
pub use karo_gate_ci::ci;
pub use karo_gate_cohort::{close_check, make_docs, open_features, push};
pub use karo_gate_core::{codeid, logs, word_origin, Reply};
pub use karo_gate_places as places;
pub use karo_gate_plan::plan;
pub use karo_gate_plan_procedure::procedure;
pub use karo_gate_process_claims::process;
pub use karo_gate_reviews::reviews;
pub use karo_gate_rustc::rustc;
pub use karo_gate_spec_files as spec_files;
use karo_gate_task_base::project::close_owed;
pub use karo_gate_tree::{delta, lock, stamp, state, top};
use karo_project::listed::{file, COMMANDS, LANDING};

pub mod find;
pub mod layout;

// The program's name, its `[[bin]]`.
pub const NAME: &str = "karo-gate-rest";

// A verb's arm: the reply to the words after the verb.
pub type Arm = fn(&[String]) -> Reply;

// The verbs this program answers: `scripts/gates/karo-gate.sh`'s `rest` arm, word for word (`rust/gate/src/lib.rs`'s test holds the
// two equal).
pub const VERBS: &[&str] = &[
    "stamp",
    "delta",
    "ci",
    "cohort",
    "switches",
    "github-token",
    "plan",
    "rust",
    "push-gate",
    "push-checks",
    "lock",
    "own-make",
    "state",
    "content-ids",
    "log",
    "escape",
    "json-field",
    "record",
    "registry",
    "arbiter",
    "checks-close",
    "gm-review",
    "open-features",
    "close-check",
    "impl-check",
    "claims",
    "tunables",
    "research-backlog",
    "claim",
    "patch",
    "page-session",
    "brief-load",
    "coord",
    "research-claims",
    "diff-run",
    "pool",
    "make-docs",
    "layout",
    "find",
    "word-origin",
    "dispatch-dropped",
];

// The command line `args` where its verb is this program's.
#[must_use]
pub fn dispatch(args: &[String]) -> Option<Reply> {
    let verb = args.first()?;
    arm(verb).map(|run| run(&args[1..]))
}

// The command line, as the program answers it (a test's door).
#[must_use]
pub fn cli(args: &[String]) -> Reply {
    karo_gate_program::cli(NAME, args, &dispatch)
}

// The arm of `verb`; `None` where the verb is not this program's.
#[must_use]
pub fn arm(verb: &str) -> Option<Arm> {
    arm_tree(verb)
        .or_else(|| arm_records(verb))
        .or_else(|| arm_tools(verb))
}

// The stamps, the delta, the switches, the push, the locks, the state, the logs: the tree and its gates.
fn arm_tree(verb: &str) -> Option<Arm> {
    Some(match verb {
        "stamp" => |a| stamp::cli(a, stamp::toplevel().as_deref(), &mut std::io::stdin()),
        "delta" => |a| delta::cli(a, Path::new("."), &mut std::io::stdin()),
        "ci" => |a| ci::gated::entry(a, &top()),
        "switches" => |a| switches(a, &top()),
        "cohort" => |a| the_projects((LANDING, "cohort"), a, &top()),
        "github-token" => |_| ci::config::github_token(&top()),
        "push-gate" => |a| push::gate_cli(a, &top()),
        "push-checks" => |a| {
            push::checks_cli(
                a,
                &gate_tree(),
                cache_off(std::env::var("KARO_CACHE_OFF").ok().as_deref()),
                places::held_in_push,
            )
        },
        "lock" => |a| lock::cli(a, Path::new("/proc")),
        "own-make" => |a| lock::own_make_cli(a, Path::new("/proc")),
        "state" => |a| state::cli(a, &top()),
        "content-ids" => |a| content_ids(a, Path::new(".")),
        "log" => |a| logs::log_cli(a, Path::new(".")),
        // whether an escape's reason clears the reason floor, for an escape taken outside a hook
        "escape" => |a| logs::usage::escape_cli(a, &mut std::io::stdin()),
        "json-field" => |a| logs::json_field(a),
        // the layout resolver for the shell scripts: one path for the tree it runs in
        "layout" => |a| layout::cli(a, &here()),
        // a feature or a task found by its number, for the shell scripts and the Makefile
        "find" => |a| find::cli(a, &mut std::io::stdin(), &top()),
        // the commit that brought a word in
        "word-origin" => |a| word_origin::cli(a, &top()),
        // the project's guards keep what they refused, so the project's program records it
        "dispatch-dropped" => |a| the_projects((COMMANDS, "dispatch-dropped"), a, &top()),
        _ => return None,
    })
}

// The plan, the checks' close, the record, the claims, the reviews and the features' state.
fn arm_records(verb: &str) -> Option<Arm> {
    Some(match verb {
        "plan" => |a| linted_plan(a, &top(), &procedure::cli, &checks::cli),
        "rust" => |a| rustc::cli(a),
        // a feature's own files are read by a crate of their own
        "record" => |a| {
            if spec_files::asked(a) {
                spec_files::cli(a)
            } else {
                handed("record", a, &gate_tree())
            }
        },
        "registry" => |a| handed("registry", a, &gate_tree()),
        "arbiter" => |a| {
            // its bundle is one of the record's heavy commands (511 T93)
            let _place = places::held_here("arbiter", a);
            arbiter::cli(a)
        },
        "checks-close" => |a| checks_door::close_cli(a),
        "gm-review" => |a| reviews::gm_review::cli(a, close_owed),
        "open-features" => |a| open_features::cli(a, Path::new(".")),
        "close-check" => |a| close_check::cli(a, close_owed),
        "impl-check" => |a| handed("impl-check", a, &gate_tree()),
        "claims" => |a| {
            if process::asked(a) {
                process::cli(a)
            } else {
                handed("claims", a, &gate_tree())
            }
        },
        "tunables" => |a| handed("tunables", a, &gate_tree()),
        "research-backlog" => |a| handed("research-backlog", a, &gate_tree()),
        _ => return None,
    })
}

// The authoring tools, the page sessions' tools, the differential runner, the pool walk and the documents.
fn arm_tools(verb: &str) -> Option<Arm> {
    Some(match verb {
        "claim" => |a| author::claim::cli(a, &here()),
        "patch" => |a| {
            author::patch::cli(
                a,
                &mut std::io::stdin(),
                &karo_os::tempdir::TempDir::new("gate-patch-selftest"),
            )
        },
        // the page sessions' tools
        "page-session" => |a| handed("page-session", a, &gate_tree()),
        "brief-load" => |a| handed("brief-load", a, &gate_tree()),
        "coord" => |a| spec_files::coord_cli(a),
        "research-claims" => |a| handed("research-claims", a, &gate_tree()),
        // the shared differential runner
        "diff-run" => |a| diff_run(a),
        // the pool walk and its index: `make pool-index`, and the review gate's `find`
        "pool" => |a| handed("pool", a, &gate_tree()),
        "make-docs" => |a| make_docs::cli(a, &here()),
        _ => return None,
    })
}

// `karo-gate switches ...`: `idle` is the gate's own mark, answered here. Any other word is answered by the program that the project of the tree
// at `root` lists as its command `switches`, since the gate holds no switch of a project's. No such line, a list that cannot be read, or a program that gave no answer is a failure, by which a step that asks
// whether it may be skipped runs.
// PROCESS: MISSING_SETTINGS_RECORD_SAID.program_unstarted_said
fn switches(args: &[String], root: &Path) -> Reply {
    if args == ["idle"] {
        return ci::idle::guarded(root, &karo_gate_core::via_make::Live);
    }
    the_projects((COMMANDS, "switches"), args, root)
}

// `karo-gate content-ids <path>...`: `<path> <id>` for each file. A `.rs` file's id is of its code without comments, so an edit of its
// comments keeps it; any other file's is its git blob id (`codeid`).
fn content_ids(paths: &[String], root: &Path) -> Reply {
    let mut files: Vec<(PathBuf, Vec<u8>)> = Vec::new();
    for path in paths {
        match std::fs::read(root.join(path)) {
            Ok(data) => files.push((PathBuf::from(path), data)),
            Err(why) => {
                return Reply {
                    stdout: String::new(),
                    stderr: format!("karo-gate: cannot read {path}: {why}\n"),
                    code: 1,
                }
            }
        }
    }
    let ids = codeid::content_ids(&files, &mut codeid::Cache::at(root));
    let mut stdout = String::new();
    for (p, id) in paths.iter().zip(ids) {
        let _ = writeln!(stdout, "{p} {id}");
    }
    Reply {
        stdout,
        stderr: String::new(),
        code: 0,
    }
}

// `karo-gate diff-run ...`: `--all`'s escape is recorded, under the session, in the guard log that every escape writes to.
fn diff_run(args: &[String]) -> Reply {
    karo_gate_diffrun::cli(
        args,
        &karo_gate_diffrun::Ctx {
            log_dir: &karo_os::log::dir(),
            session: std::env::var("CLAUDE_CODE_SESSION_ID").unwrap_or_default(),
            cwd: std::env::current_dir().unwrap_or_default(),
        },
    )
}

// `karo-gate plan <verb>`, where `make plan-delta` and `make decide` (`plan delta <F>`, `plan decide <F> <T>`) first run the push's
// spec lint over the feature's every changed file: their own lint judges the plan's sections alone, so a fault in another file of the
// feature (a figure in its research.md) would pass here and be refused at the landing. Both are run and reported together; a red lint turns the verb's success into a refusal, its dispatch
// prompt withheld. `plan` and `check` are handed in (`procedure::cli`, `checks::cli`), so a test asks them of fakes.
// PROCESS: SPEC_LINTED_BEFORE_REVIEW.run_before_round
fn linted_plan(
    words: &[String],
    root: &Path,
    plan: &dyn Fn(&[String], &Path) -> Reply,
    check: &dyn Fn(&[String], &Path) -> Reply,
) -> Reply {
    let plan = |w: &[String]| plan(w, root);
    let shown = match words.first().map(String::as_str) {
        Some("delta") => "plan-delta",
        Some("decide") => "decide",
        _ => return plan(words),
    };
    let Some(dir) = words.get(1).and_then(|f| plan::resolve_feature(f, root)) else {
        return plan(words);
    };
    // ONE READER FOR BOTH: the lint and the verb read through `karo_base::held`, so a file they both read (tasks.md, its finished parts,
    // the archive's index) is read once a call, and git lists the tree's changed files once (S2304); neither writes a file it reads
    let (lint, done) = plan::held_reads(|| {
        let lint = check(
            &[
                "spec-lint".to_owned(),
                "--delta".to_owned(),
                root.display().to_string(),
                dir.display().to_string(),
            ],
            root,
        );
        (lint, plan(words))
    });
    if lint.code == 0 {
        return done;
    }
    let stdout = if done.code == 0 {
        String::new()
    } else {
        done.stdout
    };
    Reply {
        stdout,
        stderr: format!("{}{}{}{shown}: refused - the spec lint above, which the push runs over this feature's every changed file (451 T527): fix each finding in the form it names and run make {shown} again\n", done.stderr, lint.stdout, lint.stderr),
        code: 1,
    }
}

// The tree the wrapper started this binary from (`KARO_GATE_TREE`), else the repository here.
fn gate_tree() -> PathBuf {
    std::env::var_os("KARO_GATE_TREE").map_or_else(top, PathBuf::from)
}

// The working directory, where `claim`, `layout`, `make-docs` and what is [`handed`] over start.
fn here() -> PathBuf {
    std::env::current_dir().unwrap_or_default()
}

// `KARO_CACHE_OFF` set to anything but empty or `0` turns the content cache off.
fn cache_off(value: Option<&str>) -> bool {
    value.is_some_and(|v| !v.is_empty() && v != "0")
}

// `karo-gate <name> <word>...`, handed over to the program that the project of the tools' tree `root` lists as its command `name`: it runs in
// the caller's folder with this process's own input and output, so it is asked of a text of any length and what it says is seen at once.
// Its exit is the answer; none listed, or one that did not run to its end, is a failure.
// PROCESS: MISSING_SETTINGS_RECORD_SAID.program_unstarted_said
fn handed(name: &str, args: &[String], root: &Path) -> Reply {
    let (code, stderr) = match karo_os::listed::handed((root, &here()), (COMMANDS, name), args) {
        Ok(Some(code)) => (code, String::new()),
        Ok(None) => (2, unlisted(COMMANDS, name)),
        Err(why) => (2, format!("karo-gate {name}: {why}\n")),
    };
    Reply {
        stdout: String::new(),
        stderr,
        code,
    }
}

// What is said of a command that the project's list of `kind` has no line for.
fn unlisted(kind: &str, name: &str) -> String {
    let list = file(kind);
    format!("karo-gate {name}: the project lists no command `{name}` in {list}\n")
}

// `karo-gate <name> <word>...`, answered by the program that the project of the tree at `root` lists as `name` in its list of `kind`. None
// listed, a list that cannot be read, or a program that gave no answer is a failure: never a cohort that is not owed, nor a step to skip.
// PROCESS: MISSING_SETTINGS_RECORD_SAID.program_unstarted_said
fn the_projects((kind, name): (&str, &str), args: &[String], root: &Path) -> Reply {
    let refused = |stderr: String| Reply {
        stdout: String::new(),
        stderr,
        code: 2,
    };
    match karo_os::listed::named(root, (kind, name), args) {
        Ok(Some(said)) => Reply {
            stdout: said.out,
            stderr: said.err,
            code: said.code,
        },
        Ok(None) => refused(unlisted(kind, name)),
        Err(why) => refused(format!("karo-gate {name}: {why}\n")),
    }
}

// the git in memory its tests ask through `karo_git_seam` (S2363)
#[cfg(test)]
use karo_held_git as _;

#[cfg(test)]
mod tests;
