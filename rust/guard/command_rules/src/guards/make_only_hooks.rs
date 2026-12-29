// PROCESS: EVERYTHING_RUNS_THROUGH_MAKE.run_by_target
// PROCESS: WHO_MAY_WRITE_WHERE.make_only
// `make-only-hooks`: every operation goes through its make target, so an expensive run can first ask whether a cheaper one would do.
// An engine entry point, a bare cargo or rustfmt, a Rust binary of ours run directly, a make given its own makefile or recipe, a
// variable set twice in one make call, an override given on the command line (`REF_OK=`, `REF_WHY=`, `GATE_OK=`) and a guard file
// written from the shell are refused; an entry point that a make target wraps is rewritten into that target. `GUARD_EDIT_OK` with a
// reason is the escape, and passes a run only where the reason names the rule it broke (`waived`).

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};
use std::sync::LazyLock;

use fancy_regex::Regex;
use serde_json::{json, Value};

use crate::guards::guard_file_hooks::{held, named, project_makefile};
use karo_base::escape::{enough, escape_or_refuse, reasons_used, Escape};
use karo_base::make::own_recipe::gives_own_recipe;
use karo_base::make::{DIRS, POS};
use karo_base::state::field;
use karo_hooks::protocol::{Answer, Event, Guard};
use karo_os::log;
use karo_os::session::Session;
use karo_text::regex::Lazy;
use karo_text::shape::{
    blank, blank_heredocs, quoted_spans, shell_quoted_spans, strip_heredocs, strip_quotes,
};
use karo_tree_walk::tree::{uncommented, walk_scripts, Target, Walk, NOT_TEXT};

mod edits;
mod foreign;
mod own_build;
mod runs;
mod wrapped;
mod writes;
use interp::Body;
pub use wrapped::wrapped;
use wrapped::{group, makefile_for};
use writes::{
    bound_run, doubled_var, kept, reaches, replace_suites, text_tool, walked_write,
    without_stored_text, write_via_name, PY_WRITES,
};

pub(crate) mod interp;

pub const GUARD: Guard = Guard {
    name: "make-only-hooks",
    events: &["PreToolUse"],
    matcher: "Bash",
    decide,
};

// The guard files by name, for the patterns over a command's text: the guards' own sources (every file there but a test file), the
// two dispatchers and the hook entries' launcher among them. Those last three are whole names: were a word or a dash allowed before
// `karo-guard.sh`, the dispatcher's own suite, `tests/hooks/test-karo-guard.sh`, would count as a guard file. It is the name's end alone: a
// pattern that must cross the path before it writes `[\w./-]*` itself, and one that needs no path does not, since that run, tried again
// from each byte of a path, is most of what a search costs.
static GUARD_FILE: karo_project::Kept<String> = karo_project::Kept::new(|| {
    // the project's own guards and their libraries stand in the folders its names give, held as the tooling's are (`guard_files::named`)
    let own = karo_paths::guard_files::own_folders().map(|folder| {
        let folder = fancy_regex::escape(folder);
        format!(r"|{folder}/(?:src/(?!(?:[\w.-]+/)*tests(?:\.rs|/))[\w./-]+|Cargo\.toml)")
    });
    // and its table of time budgets, at its home and in the settings folder, where it once stood
    let table = karo_project::here().file("budget-table");
    let table = table.zip(karo_paths::guard_files::budgets_name());
    let table = table.map(|(file, name)| {
        let [file, name] = [file, name].map(fancy_regex::escape);
        format!(r"|{file}|(?:docs/|\.)settings/{name}")
    });
    let own: String = own.chain(table).collect();
    format!(
        r"(?:Makefile|scripts/make/[\w-]+\.mk|-hooks\.sh|settings\.json|tests/rolls\.py|(?:docs/|\.)settings/(?:switches\.toml|work-budget\.json)|\.settings/project/guards\.toml|crates/trials/work-budget\.json|rust/guard/(?:[a-z_]+/){{0,2}}src/(?!(?:[\w.-]+/)*tests(?:\.rs|/))[\w./-]+|rust/guard/(?:[a-z_]+/){{0,2}}Cargo\.toml|(?<![\w-])karo-(?:guard|kept)\.sh|(?<![\w.-])karo-hook(?![\w.-]){own})"
    )
});
// The names a command must hold before its writes are resolved: each guard file's last part alone, so that a write after a `cd` into
// its directory (`cd .settings && cat > switches.toml`) still names it.
const GUARD_NAMES: &[&str] = &[
    "Makefile",
    ".mk",
    "-hooks.sh",
    "settings.json",
    "rolls.py",
    "switches.toml",
    "work-budget.json",
    "guards.toml",
];
// What else makes a command worth walking: the guards' own sources, whose names are directories, a manifest and three scripts, not
// suffixes. A write is never cleared by one of these names, as it can be by one of `GUARD_NAMES`: a `.rs` file overrules a pattern only
// where the walk placed it in scratch, and only for its own statement. `karo-hook` is the launcher's whole name, distinct enough to
// screen by.
const SOURCE_NAMES: &[&str] = &[
    "guard/src",
    "guard/shared",
    "guard/run_state",
    "guard/command_rules",
    "guard/upkeep",
    "guard/session",
    "guard/builders",
    "guard/questions",
    "guard/tree_rules",
    "Cargo.toml",
    "karo-guard.sh",
    "karo-kept.sh",
    "karo-hook",
];
const SUITE_NAME: &str = "<a-suite>";

fn re(pattern: &str) -> Regex {
    karo_text::regex::build(pattern).unwrap_or_else(|e| unreachable!("{pattern}: {e}"))
}

fn hit(pattern: &Regex, text: &str) -> bool {
    pattern.is_match(text).unwrap_or(false)
}

macro_rules! lazy {
    ($name:ident, $pattern:expr) => {
        static $name: LazyLock<Regex> = LazyLock::new(|| re(AsRef::<str>::as_ref(&$pattern)));
    };
}

const STORED_WORD: &str = r"(?:[\w./~+,:@%=-]|\$[A-Za-z_]\w*|\$\{[A-Za-z_]\w*\})+";
static STORED_HEREDOC: Lazy = Lazy::new(
    |t| t.contains("<<"),
    || {
        re(&format!(
            r#"(?s)^\s*(?:(?:[A-Za-z]|[a-z_][a-z0-9_]*)=[\w./~:@%+,=-]*\s*;\s*)*(?:cat(?:[ \t]*>>?[ \t]*{STORED_WORD})?|tee(?:[ \t]+-a)?(?:[ \t]+{STORED_WORD})+)[ \t]*<<(-?)[ \t]*(?:'([^'\n]+)'|"([^"\\\n]+)"|\\([^\s'"\\;&|<>()`]+))[ \t]*(?:>>?[ \t]*{STORED_WORD})?[ \t]*\n(.*?)\n(\t*)(?:\2|\3|\4)\n*$"#
        ))
    },
);
lazy!(
    ENTRY_MODULE,
    format!(r"{POS}{DIRS}python3?\s+(?:-\S+\s+)*-m\s+l7r\.diagram\.")
);
lazy!(
    CARGO,
    format!(
        // by its path or behind a `\` too: the shell runs `\cargo` as cargo. Any word after it counts, since a list of the subcommands
        // refused lets through each one it leaves out
        r"{POS}\\?{DIRS}cargo[ \t]+[^\s;&|()<>#=]"
    )
);
// The questions of cargo that compile, format and install nothing, which no make target answers.
lazy!(
    CARGO_QUERY,
    r"cargo[ \t]+(?:\+\S+[ \t]+)?(?:(?:-q|-v+|--quiet|--verbose|--offline|--locked|--frozen)[ \t]+)*(?:metadata|tree|pkgid|locate-project|version|help|--version|-V|--help|-h|--list)(?=\s|$|[;&|()<>])"
);
lazy!(
    RUSTFMT,
    format!(
        r"(?:{POS}|(?:^|\W){}|-exec(?:dir)?\s+){DIRS}rustfmt(?:[^\w.-]|$)",
        karo_text::spelled::wrapper_text("xargs")
    )
);
lazy!(
    RUSTFMT_INFO,
    r"(?:\S*/)?rustfmt\s+(?:--version|-V|--help|-h)(?=\s*(?:$|[;&|\n)]))"
);
// Every program the workspace builds, the gate's one an area (`karo-gate-land`, as `karo_text::names::is_gate` reads them) by their form, and so a
// project's own (`karo-<folder>-<package>`, F532.T24), a folder of such a name let through;
// `tests/programs.rs` holds this to the workspace's manifests, so a program added outside that form is red there until it is named here.
const BINARIES: &str = r"(?:(?:karo-guard|karo-gate(?:-[a-z]+)?|l7r-pool|karo-rust|l7r-browser|l7r-embed|l7r-building-maps|hamlet)(?:[^\w.-]|$)|karo-[a-z]+-[a-z-]+(?:[^\w./-]|$))";
lazy!(BINARY, format!(r"{POS}{DIRS}{BINARIES}"));
// a name bound to a binary's path; `bound_run` asks whether it is run at a command position
lazy!(
    BOUND,
    format!(r"(?<![\w$])([A-Za-z_]\w*)=(?:[^\s;&|()]*/)?{BINARIES}")
);
// the words after a make, in the first group or the second; a make with none is no match, having no variable to double
lazy!(
    MAKE_ARGS,
    format!(r"{POS}(?:make([^\w\n;|&][^\n;|&]*)|\$\(MAKE\)(\w[^\n;|&]*))")
);
lazy!(ASSIGN, r"(?<!\S)([A-Za-z_][A-Za-z0-9_]*)=");
// ESCAPE OWES NO RECORD: GATE_OK - a command that spells it as a make variable is told how to write it
lazy!(OVERRIDE, r"\b(?:REF_WHY|REF_OK|GATE_OK)=");
lazy!(AT_MAKE, format!(r"{POS}make(?:\W|$)"));
lazy!(AT_OVERRIDE, format!(r"{POS}(?:REF_WHY|REF_OK|GATE_OK)="));
static SUITE: Lazy = Lazy::new(
    |t| t.contains("tests/hooks/test-"),
    || re(r"[\w./-]*tests/hooks/test-[\w-]*-hooks\.sh"),
);
lazy!(REDIR, r"^(?:\d?>>?&?\S+|\d?<\S+)$");
lazy!(
    ENTRY_RUN,
    r"(?:\S*/)?python3?\s+(?:-\S+\s+)*-m\s+l7r\.diagram\.([\w.]+)"
);
lazy!(
    RECIPE_ARG,
    r"\$\(ARGS\)|\$\(or \$\((\w+)\),([^)]*)\)|\$\(if \$\((\w+)\),([^,]*),\)|(\S+)"
);
lazy!(RUN_LINE, r"^\$\(RUN\)\.([\w.]+)\s*(.*)$");
lazy!(LABEL_MODULE, r"-m\s+(l7r\.diagram\.[\w.]+)");
lazy!(LABEL_TARGET, r"\bmake\s+([a-z][\w-]*(?:\s+[A-Z_]+=\S*)*)");

// The verdict: `ok`, `guard-edit-ok` for the escape, the rule broken, or `make-dup-var:<name>`; `here` is where the command starts.
#[must_use]
pub fn classify_at(cmd: &str, here: &str) -> String {
    if cmd.is_empty() {
        return "ok".to_owned();
    }
    let whys = reasons_used(cmd, "GUARD_EDIT_OK");
    let bare = strip_heredocs(cmd);
    if let Some(rule) = broken_run(cmd, &uncommented(&bare), &whys) {
        return rule;
    }
    if !whys.is_empty() {
        return "guard-edit-ok".to_owned();
    }
    let holds = |f: &str| held(f) || (kept(cmd) && named(f));
    let writes = |run: &str, at: &str| {
        guard_write(run, &strip_quotes(&strip_heredocs(run)), at, 0, false)
            || reaches(run, at, &holds, 0)
    };
    if interp::any_run(cmd, here, "/", 0, &writes) {
        return "guard-write".to_owned();
    }
    "ok".to_owned()
}

// PROCESS: EVERYTHING_RUNS_THROUGH_MAKE.fault_escaped
// Whether one of an escape's reasons passes `rule`: it names the rule as its refusal prints it, and gives a reason beside
// the name. The token is also the permit of a guard file's shell write, and a comment written for such an edit names no rule, so it
// passes no run beside it.
fn waived(whys: &[String], rule: &str) -> bool {
    let beside = |why: &String| why.replace(rule, "");
    whys.iter()
        .any(|why| why.contains(rule) && enough(beside(why).trim_matches([' ', ':', '-', ','])))
}

// The rule on what may be run that the command breaks, but for one that `whys` pass. `bare` is the command with no heredoc body and no
// comment, since a comment runs nothing.
fn broken_run(cmd: &str, bare: &str, whys: &[String]) -> Option<String> {
    // PROCESS: EVERYTHING_RUNS_THROUGH_MAKE.mention_passes
    let clean = strip_quotes(bare);
    let judged = |rule: &str| !waived(whys, rule);
    // each pattern below is compiled only for a command holding what it must name: compiling them all took 11 ms of every `make` call
    // PROCESS: EVERYTHING_RUNS_THROUGH_MAKE.makefile_own
    if judged("foreign-makefile") && gives_own_recipe(bare) {
        return Some("foreign-makefile".to_owned());
    }
    if cmd.contains("l7r.diagram") && judged("engine-entry-point") && hit(&ENTRY_MODULE, &clean) {
        return Some("engine-entry-point".to_owned());
    }
    // PROCESS: EVERYTHING_RUNS_THROUGH_MAKE.cargo_refused
    // each question becomes a word that is no cargo run, so a run beside it is still read
    if cmd.contains("cargo")
        && judged("bare-cargo")
        && hit(&CARGO, &CARGO_QUERY.replace_all(&clean, "cargo-query"))
    {
        return Some("bare-cargo".to_owned());
    }
    // a rustfmt at a command position, or run by `xargs` or `find -exec`; asking its version or help formats nothing
    if cmd.contains("rustfmt")
        && judged("bare-rustfmt")
        && hit(&RUSTFMT, &RUSTFMT_INFO.replace_all(&clean, " "))
    {
        return Some("bare-rustfmt".to_owned());
    }
    // PROCESS: EVERYTHING_RUNS_THROUGH_MAKE.binary_refused
    // a Rust binary of ours that `BINARIES` names, since make is the one entry point
    // the project's own programs are told by words of their own, since they keep their names when the tooling's change (F532.T38)
    let named = [
        "karo-",
        "l7r-pool",
        "l7r-browser",
        "l7r-embed",
        "-maps",
        "hamlet",
    ];
    if named.iter().any(|n| cmd.contains(n))
        && judged("bare-binary")
        && (hit(&BINARY, &clean) || bound_run(&clean, bare))
    {
        return Some("bare-binary".to_owned());
    }
    if cmd.contains("make") && cmd.matches('=').count() >= 2 && judged("make-dup-var") {
        let name = doubled_var(&clean);
        if !name.is_empty() {
            return Some(format!("make-dup-var:{name}"));
        }
    }
    // PROCESS: EVERYTHING_RUNS_THROUGH_MAKE.prompt_answered
    if (cmd.contains("REF_") || cmd.contains("GATE_OK"))
        && judged("inline-override")
        && hit(&OVERRIDE, &clean)
        && (hit(&AT_MAKE, &clean) || hit(&AT_OVERRIDE, &clean))
    {
        return Some("inline-override".to_owned());
    }
    None
}

// Whether a command started in `here` can name a guard's source by the rest of its path alone, which holds none of the names: the shell
// stands in `rust/guard` already, or goes to a `guard` from beside or above it (`cd ../guard`, `cd rust && cd guard`). It is a screen
// only, and what is written is the walk's to say.
fn beside_guards(cmd: &str, here: &str) -> bool {
    let words: Vec<&str> = cmd
        .split(|c: char| c.is_whitespace() || ";&|()\"'".contains(c))
        .filter(|w| !w.is_empty())
        .collect();
    let to_guard = |to: &str| to.trim_end_matches('/').rsplit('/').next() == Some("guard");
    format!("{here}/").contains("/rust/guard/")
        || words
            .windows(2)
            .any(|w| matches!(w[0], "cd" | "pushd") && to_guard(w[1]))
}

// Whether the command names an interpreter whose program is read by its joins alone.
fn runs_foreign(cmd: &str) -> bool {
    interp::OTHERS.iter().any(|lang| cmd.contains(lang))
}

// Whether the command writes a guard file from the shell: by the walk's writes, by the patterns over the text, or through an
// interpreter - a shell's body judged as a command of its own, another's by the files it names - with a `for` loop's variable read once
// for each word. `depth` counts the bodies and loops already entered; `looped` is a loop's own reading, whose loops are all read already.
fn guard_write(cmd: &str, clean: &str, here: &str, depth: usize, looped: bool) -> bool {
    // the crates' directory and what stands below it may be named apart (`cd rust/guard && sed -i .. shared/os/src/log.rs`)
    let apart = |text: &str| text.contains("rust/guard") && text.contains("src/");
    // the project's own guards and their libraries, as the tools' below, and its table of budgets: `rust/` may be named apart
    let own = |text: &str| {
        karo_paths::guard_files::own_folders()
            .map(|own| own.trim_start_matches("rust/"))
            .chain(karo_paths::guard_files::budgets_name())
            .any(|own| text.contains(own))
    };
    let names = |text: &str| {
        apart(text)
            || own(text)
            || GUARD_NAMES
                .iter()
                .chain(SOURCE_NAMES)
                .any(|n| text.contains(n))
    };
    // a script file's guard files are named in its text, not in the command, so a Python command that names none is walked for them; the
    // one walk is read for both questions, since it is the dearest reading of the command. A program that writes can join a guard file's
    // path from pieces that hold none of the names, so its joins are read as the paths they make
    let named_here = names(cmd) || beside_guards(cmd, here);
    let entered = |body: &str, looped: bool| {
        let clean = strip_quotes(&strip_heredocs(body));
        guard_write(body, &clean, here, depth + 1, looped)
    };
    let inner = |body: &str| entered(body, false);
    let in_bodies = || {
        depth < interp::DEPTH
            && interp::bodies(cmd).iter().any(|body| match body {
                Body::Shell(text) => inner(text),
                Body::Program { lang, text } => interp::foreign_names_guard(lang, text, here),
            })
    };
    // so can a Perl, Ruby or Node program, which the walk does not carry. No `for` loop is expanded for one: each word of each loop would
    // be a reading of the whole command, for a command that names no guard file
    if !named_here && runs_foreign(cmd) && in_bodies() {
        return true;
    }
    if !named_here && !cmd.contains("python") {
        return false;
    }
    let home = std::env::var("HOME").unwrap_or_default();
    // a Python program that writes is a write where the shell stands, whether it comes from `-c`, from stdin or from a script file
    let Walk { targets, .. } = walk_scripts(cmd, Some(here), "", &home);
    if !named_here
        && !targets.iter().any(|t| {
            t.program.as_deref().is_some_and(|b| {
                names(b)
                    || (t.how != "read"
                        && interp::joined_guard(b, t.path.as_deref())
                            .is_some_and(|whole| names(&whole)))
            })
        })
    {
        return false;
    }
    let Some(programs) = walked_write(cmd, clean, &targets) else {
        return true;
    };
    // A program the walk placed in scratch is no Python write of a guard file, and any other it read is read as its code alone, so a
    // call or a binding quoted in its strings is none. Each is replaced only where its text stands once; the patterns read the rest.
    let raw = programs
        .iter()
        .fold(without_stored_text(cmd), |text, (body, scratch)| {
            if text.matches(body.as_str()).count() == 1 {
                let seen = if *scratch {
                    " ".repeat(body.len())
                } else {
                    interp::code(body)
                };
                text.replacen(body.as_str(), &seen, 1)
            } else {
                text
            }
        });
    let raw = interp::without_spelled_prose(cmd, interp::without_unrun(cmd, raw));
    let raw = replace_suites(&interp::without_edits(cmd, raw));
    let in_loops = || {
        !looped
            && depth < interp::DEPTH
            && interp::loop_expansions(cmd)
                .iter()
                .any(|e| entered(e, true))
    };
    PY_WRITES.iter().any(|p| p.is_match(&raw)) || write_via_name(&raw) || in_bodies() || in_loops()
}

// PROCESS: GUARD_EDIT_STATES_REASON.makefile_permit_only
// Whether the command writes the root Makefile of a checkout or a piece of it, which no trailing comment passes: a write the walk places on it, a
// Python program that names it and writes, or either inside a shell's body or a `for` loop. Only a write placed on that very file
// counts: one the walk cannot place (`$F/Makefile`, a `find -exec`) keeps the comment, since the refusal it answers may be a fault.
fn writes_project_makefile(cmd: &str, here: &str, depth: usize, looped: bool) -> bool {
    let root = |p: &str| held(p) && project_makefile(p);
    let inner = |body: &str| writes_project_makefile(body, here, depth + 1, false);
    let in_bodies = || {
        depth < interp::DEPTH
            && interp::bodies(cmd).iter().any(|body| match body {
                Body::Shell(text) => inner(text),
                Body::Program { lang, text } => {
                    interp::foreign_names(lang, text, here, &root).is_some()
                }
            })
    };
    if !["Makefile", ".mk", "python"]
        .iter()
        .any(|w| cmd.contains(w))
    {
        return runs_foreign(cmd) && in_bodies();
    }
    let home = std::env::var("HOME").unwrap_or_default();
    let Walk { targets, .. } = walk_scripts(cmd, Some(here), "", &home);
    let placed = targets.iter().filter(|t| t.how != "read").any(|t| {
        let at = t.path.as_deref();
        t.program.as_deref().map_or_else(
            || at.is_some_and(|p| root(p) && text_tool(&t.whole)),
            |b| {
                interp::changes_files(b, at)
                    && interp::program_names(&interp::code(b), at, true, false, &root).is_some()
            },
        )
    });
    placed
        || in_bodies()
        || (!looped
            && depth < interp::DEPTH
            && interp::loop_expansions(cmd)
                .iter()
                .any(|e| writes_project_makefile(e, here, depth + 1, true)))
}

// `cmd` with heredoc bodies and quoted strings replaced by spaces of the same length, so a match in it sits at the same offset in the raw text.
fn masked(cmd: &str) -> String {
    let text = blank_heredocs(cmd);
    let quotes: Vec<_> = mask_quotes(&text)
        .into_iter()
        .map(|(at, end)| (at, end + 1))
        .collect();
    blank(&text, &quotes, ' ')
}

// Whether `-c ` or `-c\t` stands just before the quote at `at`, so that it opens a string that is run.
fn after_dash_c(text: &str, at: usize) -> bool {
    at >= 3 && matches!(&text.as_bytes()[at - 3..at], b"-c " | b"-c\t")
}

// The quoted strings `masked` blanks, each as the bytes of its opening and its closing quote: the command's own as the shell reads
// them (shape's `shell_quoted_spans`), but a string just after `-c` is run, so it is kept and the strings inside it are masked in turn.
// PROCESS: EVERYTHING_RUNS_THROUGH_MAKE.mention_passes
fn mask_quotes(text: &str) -> Vec<(usize, usize)> {
    let mut spans = Vec::new();
    for (at, end) in shell_quoted_spans(text) {
        if after_dash_c(text, at) {
            let run = run_string_quotes(&text[at + 1..end]);
            spans.extend(run.into_iter().map(|(a, b)| (at + 1 + a, at + 1 + b)));
        } else {
            spans.push((at, end));
        }
    }
    spans
}

// The quoted strings inside a run string: shape's `quoted_spans`, since that text can be a program's and in a `"` string its inner
// quotes stand escaped, but a quote just after `-c` opens none, and the reading goes on from the character after it. This is a scan
// rather than the pattern `(?s)(?<!-c )(?<!-c\t)(["'])(?:\\.|(?!\1).)*\1`, whose strings it finds: the pattern can take a backslash
// alone or with the character after it, so a quote that nothing closes, with n backslashes after it, costs 2^n readings, and forty of
// them held the guard past 10 s. A test in `tests.rs` holds the two equal on every text of up to 3 pieces.
fn run_string_quotes(text: &str) -> Vec<(usize, usize)> {
    let (mut spans, mut from) = (Vec::new(), 0);
    'read: loop {
        for (at, end) in quoted_spans(&text[from..]) {
            let (at, end) = (from + at, from + end);
            if after_dash_c(text, at) {
                from = at + 1;
                continue 'read;
            }
            spans.push((at, end));
        }
        return spans;
    }
}

fn block(rule: &str, reason: &str, instead: &str) -> String {
    format!("BLOCKED: {reason}\nRun this instead:  {instead}\nFired on correct work: <the command>  # GUARD_EDIT_OK: {rule} <reason: 2+ words, 8+ characters>  (keep the name).")
}

fn rewrite(input: &Value, command: &str, context: String) -> Vec<Answer> {
    let mut updated = input.clone();
    updated["command"] = json!(command);
    vec![Answer::Rewrite(updated), Answer::Notice(context)]
}

// PROCESS: GUARD_EDIT_STATES_REASON.makefile_permit_only
const MAKEFILE_COMMENT: &str = "BLOCKED: a shell write of the Makefile or a scripts/make/ file, which no GUARD_EDIT_OK comment passes.\n\nRun this instead:  make guard-edit FILE=<that file> WHY=\"<reason: 2+ words, 8+ characters>\", then the Edit tool, or the same git command; run the rest of the command, if any, without that write.";

// What this guard needs from outside the call.
pub(crate) struct Ctx {
    pub(crate) tree: PathBuf,
    pub(crate) here: PathBuf,
}

pub(crate) fn judge(event: &Event, session: &Session, ctx: &Ctx) -> Vec<Answer> {
    let null = Value::Null;
    let input = event.input.get("tool_input").unwrap_or(&null);
    let cmd = field(input, "command");
    let given = field(&event.input, "cwd");
    let start = if given.is_empty() {
        ctx.here.to_string_lossy().into_owned()
    } else {
        given.to_owned()
    };
    let verdict = classify_at(cmd, &start);
    let shown: String = cmd.chars().take(200).collect();
    let fire =
        |what: &str, rule: &str| log::fire("make-only", what, &shown, rule, &event.input, session);
    let refuse = |rule: &str, reason: &str, instead: &str| {
        fire("blocked", rule);
        vec![Answer::Refuse(block(rule, reason, instead))]
    };
    if let Some(name) = verdict.strip_prefix("make-dup-var:").map(str::to_owned) {
        return refuse(
            "make-dup-var",
            &format!(
                "this make call sets {name} twice, and make silently keeps only the last value."
            ),
            &format!(
                "one call with {name}=\"<a> <b>\" (a quoted list), or one make call per value"
            ),
        );
    }
    // PROCESS: EVERYTHING_RUNS_THROUGH_MAKE.own_build_refused
    if let Some(answers) = own_build_refused(cmd, &start, &ctx.tree, &fire) {
        return answers;
    }
    match verdict.as_str() {
        "guard-edit-ok" => {
            // PROCESS: GUARD_EDIT_STATES_REASON.makefile_permit_only
            // asked before the reason, so that a bare comment is not told to add one that is then refused
            let root = |f: &str| held(f) && project_makefile(f);
            let writes = |run: &str, at: &str| {
                writes_project_makefile(run, at, 0, false) || reaches(run, at, &root, 0)
            };
            if interp::any_run(cmd, &start, "/", 0, &writes) {
                fire("blocked", "root-makefile-comment");
                return vec![Answer::Refuse(MAKEFILE_COMMENT.to_owned())];
            }
            let escape = escape_or_refuse(cmd, "GUARD_EDIT_OK");
            if let Escape::Refused(text) = escape {
                fire("blocked", "GUARD_EDIT_OK-no-reason");
                return vec![Answer::Refuse(text)];
            }
            if let Escape::Escaped(_) = escape {
                let why = reasons_used(cmd, "GUARD_EDIT_OK").join("; ");
                log::fire("make-only", "escaped", &why, "guard-edit-ok", &event.input, session);
            }
            Vec::new()
        }
        "bare-cargo" => refuse(&verdict, "cargo run outside make.", "make static (clippy, rustfmt --check) | make format FILE=<path> or make format CRATE=<dir> (rustfmt, that file or crate alone) | make rust-test (cargo test)"),
        "bare-rustfmt" => refuse(&verdict, "rustfmt run outside make: it rewrites a file's `mod` children too.", "make format FILE=<path> (that file alone) | make format CRATE=<dir> (one crate) | make static (rustfmt --check)"),
        "bare-binary" => refuse(&verdict, "a Rust binary run directly rather than through make.", "make hooks-test (the guards) | make hamlet SPEC=pool/hamlets/<name>/<name>.spec.json | make cohort"),
        "foreign-makefile" => refuse(&verdict, "a make given a makefile (`-f`) or a recipe (`--eval`) on its command line. This project's targets are in its own Makefile.", "make <target>   (from the repository root)"),
        "engine-entry-point" => match wrapped(cmd, &makefile_for(given, &ctx.tree)) {
            Ok(fixed) => {
                fire("rewrote", "entry-point");
                let module = group(&LABEL_MODULE, cmd).unwrap_or(String::from("l7r.diagram..."));
                let target = group(&LABEL_TARGET, &fixed).unwrap_or(String::from("<target>"));
                let note = format!("`python3 -m {module}` was rewritten to `make {target}`, the target that wraps it - every engine entry point here is invoked through its make target (`make help` lists them). Corrected rather than refused, because a refusal costs a model round trip.");
                rewrite(input, &fixed, note)
            }
            Err(why) => refuse(&verdict, &format!("an engine entry point run outside make - {why}."), "make <target>   (make help lists the operations)"),
        },
        "inline-override" => refuse(&verdict, "an override supplied on the command line, which skips the prompt whose default answer is CANCEL.", "make <target>   without the override, and answer the prompt if it appears"),
        // PROCESS: GUARD_EDIT_STATES_REASON.shell_route
        // PROCESS: EVERYTHING_RUNS_THROUGH_MAKE.shell_guard_write
        // This text gives the escape itself, as a trailing comment, so it takes no "If this fired" line from `block`, which would give it
        // twice. A marker inside the text being written does not count because a guard file's text may already hold one.
        "guard-write" => {
            fire("blocked", &verdict);
            vec![Answer::Refuse(String::from("BLOCKED: a GUARD FILE written from a shell command. Either:\n  make guard-edit FILE=<the guard file> WHY=\"<reason: 2+ words, 8+ characters>\", then the Edit tool or the same git command\n  <command>  # GUARD_EDIT_OK: <reason: 2+ words, 8+ characters>   (a trailing comment, not inside the text written)\nThe Makefile and scripts/make/ take the first alone. rust/gate/crates/trials/work-budget.json takes the comment alone, and never for a figure: `make budget-change PHASE=<stage> TO=<ops> WORDS=\"<the GM's words>\"` (a first budget: `make budget-set`)"))]
        }
        _ => Vec::new(),
    }
}

// The refusal of a tool's own build that the task does not need, its escape logged; none where the command asks for none or the task has
// changed the tool.
fn own_build_refused(
    cmd: &str,
    start: &str,
    tree: &Path,
    fire: &dyn Fn(&str, &str),
) -> Option<Vec<Answer>> {
    let (which, dir) = own_build::typed(cmd, start)?;
    if !own_build::spare(tree, &dir, &which) {
        return None;
    }
    match escape_or_refuse(cmd, own_build::ESCAPE) {
        Escape::Escaped(_) => {
            // ESCAPE RECORDED HERE: OWN_BUILD_OK
            fire("escaped", "own-build");
            None
        }
        Escape::Refused(text) => {
            fire("blocked", "OWN_BUILD_OK-no-reason");
            Some(vec![Answer::Refuse(text)])
        }
        _ => {
            fire("blocked", "own-build");
            Some(vec![Answer::Refuse(own_build::refusal(&which))])
        }
    }
}

fn decide(event: &Event, session: &Session) -> Vec<Answer> {
    let here = std::env::current_dir().unwrap_or_default();
    let tree =
        std::env::var("KARO_GUARD_TREE").map_or_else(|_| here.clone(), karo_base::kept_tree::files);
    judge(event, session, &Ctx { tree, here })
}

#[cfg(test)]
mod tests;
