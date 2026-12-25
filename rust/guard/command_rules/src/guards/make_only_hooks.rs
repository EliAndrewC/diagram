// PROCESS: EVERYTHING_RUNS_THROUGH_MAKE.run_by_target
// PROCESS: WHO_MAY_WRITE_WHERE.make_only
// `make-only-hooks`: every operation goes through its make target, so an expensive run can first ask whether a cheaper one would do.
// An engine entry point, a bare cargo or rustfmt, a Rust binary of ours run directly, a foreign makefile, a variable set twice in one
// make call, an override given on the command line (`REF_OK=`, `REF_WHY=`, `GATE_OK=`) and a guard file written from the shell are
// refused; an entry point that a make target wraps is rewritten into that target. `GUARD_EDIT_OK` with a reason is the escape,
// and passes a run only where the reason names the rule it broke (`waived`).

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};
use std::sync::LazyLock;

use fancy_regex::Regex;
use serde_json::{json, Value};

use crate::guards::guard_file_hooks::{held, named, root_makefile};
use l7r_base::escape::{enough, escape_or_refuse, reasons_used, Escape};
use l7r_base::log;
use l7r_base::make::{POS, PY};
use l7r_base::regex::Lazy;
use l7r_base::session::Session;
use l7r_base::shape::{quoted_spans, strip_heredocs, strip_quotes};
use l7r_base::state::field;
use l7r_hooks::protocol::{Answer, Event, Guard};
use l7r_tree_walk::tree::{uncommented, walk_scripts, Target, Walk};

pub(crate) mod interp;

pub const GUARD: Guard = Guard {
    name: "make-only-hooks",
    events: &["PreToolUse"],
    matcher: "Bash",
    decide,
};

// The guard files by name, for the patterns over a command's text: the guards' own sources (every file there but a test file), the
// dispatcher and the hook entries' launcher among them. Those last two are whole names: were a word or a dash allowed before
// `l7r-guard.sh`, the dispatcher's own suite, `tests/hooks/test-l7r-guard.sh`, would count as a guard file. It is the name's end alone: a
// pattern that must cross the path before it writes `[\w./-]*` itself, and one that needs no path does not, since that run, tried again
// from each byte of a path, is most of what a search costs.
const GUARD_FILE: &str = r"(?:Makefile|-hooks\.sh|settings\.json|tests/rolls\.py|docs/settings/(?:switches|work-budget)\.json|rust/guard/(?:[a-z_]+/){0,2}src/(?!(?:[\w.-]+/)*tests(?:\.rs|/))[\w./-]+|rust/guard/(?:[a-z_]+/){0,2}Cargo\.toml|(?<![\w-])l7r-guard\.sh|(?<![\w-])l7r-hook(?![\w.-]))";
// The names a command must hold before its writes are resolved: each guard file's last part alone, so that a write after a `cd` into
// its directory (`cd docs/settings && cat > switches.json`) still names it.
const GUARD_NAMES: [&str; 6] = [
    "Makefile",
    "-hooks.sh",
    "settings.json",
    "rolls.py",
    "switches.json",
    "work-budget.json",
];
// What else makes a command worth walking: the guards' own sources, whose names are directories, a manifest and three scripts, not
// suffixes. A write is never cleared by one of these names, as it can be by one of `GUARD_NAMES`: a `.rs` file overrules a pattern only
// where the walk placed it in scratch, and only for its own statement. `l7r-hook` is the launcher's whole name, distinct enough to
// screen by.
const SOURCE_NAMES: [&str; 13] = [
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
    "l7r-guard.sh",
    "l7r-kept.sh",
    "l7r-hook",
];
// The tools that change a file's mode, times or directory but never its text: a guard file `chmod +x`ed is not rewritten.
const NOT_TEXT: [&str; 5] = ["chmod", "chown", "touch", "mkdir", "rmdir"];
const SUITE_NAME: &str = "<a-suite>";

fn re(pattern: &str) -> Regex {
    l7r_base::regex::build(pattern).unwrap_or_else(|e| unreachable!("{pattern}: {e}"))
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
lazy!(
    STORED_HEREDOC,
    format!(
        r#"(?s)^\s*(?:(?:[A-Za-z]|[a-z_][a-z0-9_]*)=[\w./~:@%+,=-]*\s*;\s*)*(?:cat(?:[ \t]*>>?[ \t]*{STORED_WORD})?|tee(?:[ \t]+-a)?(?:[ \t]+{STORED_WORD})+)[ \t]*<<(-?)[ \t]*(?:'(\w+)'|"(\w+)"|\\(\w+))[ \t]*(?:>>?[ \t]*{STORED_WORD})?[ \t]*\n(.*?)\n(\t*)(?:\2|\3|\4)\n*$"#
    )
);
lazy!(
    FOREIGN,
    format!(r"{POS}make\s+(?:-\S+\s+)*(?:-f|--file|--makefile)(?:[=\s]|$)")
);
lazy!(
    ENTRY_MODULE,
    format!(r"{POS}{PY}\s+(?:-\S+\s+)*-m\s+l7r\.diagram\.")
);
lazy!(
    CARGO,
    format!(
        // by its path or behind a `\` too: the shell runs `\cargo` as cargo
        r"{POS}\\?(?:\S*/)?cargo\s+(?:\+\S+\s+)?(?:build|test|run|clippy|check|fmt|llvm-cov|bench|nextest)(?:\W|$)"
    )
);
lazy!(
    RUSTFMT,
    format!(
        r"(?:{POS}|(?:^|\W)xargs\s+(?:-\S+\s+)*|-exec(?:dir)?\s+)(?:\S*/)?rustfmt(?:[^\w.-]|$)"
    )
);
lazy!(
    RUSTFMT_INFO,
    r"(?:\S*/)?rustfmt\s+(?:--version|-V|--help|-h)(?=\s*(?:$|[;&|\n)]))"
);
// Every program the workspace builds, the gate's one an area (`l7r-gate-land`, as `l7r_base::names::is_gate` reads them) by their form;
// `tests/programs.rs` holds this to the workspace's manifests, so a program added outside that form is red there until it is named here.
const BINARIES: &str = r"(?:l7r-guard|l7r-gate(?:-[a-z]+)?|l7r-pool|l7r-rust|l7r-browser|l7r-embed|l7r-mode-a|hamlet)(?:[^\w.-]|$)";
// a path's directories hold no `=`: `b=$d/tool/l7r-guard` binds the path and runs nothing. A whole `$(...)` can be part of a path, so
// `$(pwd)/tool/l7r-guard` is a run, but a bare `)` cannot: `POS` takes the `(` in `ls $(pwd)/x` as a command's start, and the run would
// begin at `pwd` and cross the `)`
lazy!(
    BINARY,
    format!(r"{POS}(?:(?:[^\s=;&|()]|\$\([^\s()]*\))*/)?{BINARIES}")
);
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
lazy!(OVERRIDE, r"\b(?:REF_WHY|REF_OK|GATE_OK)=");
lazy!(AT_MAKE, format!(r"{POS}make(?:\W|$)"));
lazy!(AT_OVERRIDE, format!(r"{POS}(?:REF_WHY|REF_OK|GATE_OK)="));
lazy!(SUITE, r"[\w./-]*tests/hooks/test-[\w-]*-hooks\.sh");
lazy!(REDIR, r"^(?:\d?>>?&?\S+|\d?<\S+)$");
lazy!(MASK_HEREDOC, r#"(?s)<<-?\s*['"]?(\w+)['"]?\n.*?\n\s*\1\b"#);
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

// The patterns over the text, for what the shell walk cannot see (a write inside `find -exec`) or cannot place. A name ends at a space,
// the end or a separator, so `do sed -i s/a/b/ Makefile; done` is caught too. Each is searched only in a text holding the word every
// match of it holds (`Lazy`), since a guard file's name can start anywhere: on a long text a search costs milliseconds.
static SHELL_WRITES: [Lazy; 3] = [
    Lazy::new(
        |t| t.contains('>'),
        || {
            re(&format!(
                r"(?<![-\w])>>?\s*[\w./-]*{GUARD_FILE}(?:[\s;&|)]|$)"
            ))
        },
    ),
    Lazy::new(
        |t| t.contains("sed"),
        || re(&format!(r"sed\s+-i\b[^;|&]*?{GUARD_FILE}(?:[\s;&|)]|$)")),
    ),
    Lazy::new(
        |t| t.contains("tee"),
        || {
            re(&format!(
                r"tee\s+(?:-a\s+)?[\w./-]*{GUARD_FILE}(?:[\s;&|)]|$)"
            ))
        },
    ),
];
static PY_WRITES: [Lazy; 2] = [
    Lazy::new(
        |t| t.contains(".write_text"),
        || re(&format!(r#"{GUARD_FILE}["']\s*\)?\s*\)?\s*\.write_text"#)),
    ),
    Lazy::new(
        |t| t.contains("open("),
        || {
            re(&format!(
                r#"open\(\s*["'][^"']*{GUARD_FILE}["']\s*,\s*(?:mode\s*=\s*)?["'][wax]"#
            ))
        },
    ),
];
// Whether a text holds one of the two writes `write_via_name` ties a bound name to; without one no binding matters.
fn writes_a_name(text: &str) -> bool {
    text.contains(".write_text") || text.contains("open(")
}
static BINDS: [Lazy; 2] = [
    Lazy::new(writes_a_name, || {
        re(&format!(
            r#"(\w+)\s*=\s*(?:pathlib\.)?Path\(\s*["'][^"']*{GUARD_FILE}["']\s*\)"#
        ))
    }),
    Lazy::new(writes_a_name, || {
        re(&format!(r#"(\w+)\s*=\s*["'][^"']*{GUARD_FILE}["']"#))
    }),
];

// Whether a name is bound to a guard file's path and that same name is then written through: the two stand apart in the text, and only
// the name ties them.
fn write_via_name(raw: &str) -> bool {
    BINDS
        .iter()
        .flat_map(|b| {
            b.captures_iter(raw)
                .map_while(Result::ok)
                .collect::<Vec<_>>()
        })
        .any(|m| {
            let name = fancy_regex::escape(m.get(1).map_or("", |g| g.as_str())).into_owned();
            hit(&re(&format!(r"\b{name}\.write_text\s*\(")), raw)
                || hit(
                    &re(&format!(
                        r#"\bopen\(\s*{name}\s*,\s*(?:mode\s*=\s*)?["'][wax]"#
                    )),
                    raw,
                )
        })
}

// PROCESS: EVERYTHING_RUNS_THROUGH_MAKE.variable_once
// The variable one make invocation assigns twice, else "".
fn doubled_var(clean: &str) -> String {
    for m in MAKE_ARGS.captures_iter(clean).map_while(Result::ok) {
        let mut seen = Vec::new();
        for assign in ASSIGN
            .captures_iter(m.get(1).or_else(|| m.get(2)).map_or("", |g| g.as_str()))
            .map_while(Result::ok)
        {
            let name = assign.get(1).map_or("", |g| g.as_str());
            if seen.contains(&name) {
                return name.to_owned();
            }
            seen.push(name);
        }
    }
    String::new()
}

fn replace_suites(text: &str) -> String {
    let (mut out, mut from) = (String::new(), 0);
    for m in SUITE.find_iter(text).map_while(Result::ok) {
        out.push_str(&text[from..m.start()]);
        out.push_str(SUITE_NAME);
        from = m.end();
    }
    out + &text[from..]
}

// `cmd` with its body gone when the whole call is one `cat` or `tee` storing a heredoc (the shape of `STORED_HEREDOC`, its end read as
// bash reads it): text being stored names a guard file without writing one, and no other command in the call can run it.
fn without_stored_text(cmd: &str) -> String {
    let Ok(Some(m)) = STORED_HEREDOC.captures(cmd) else {
        return cmd.to_owned();
    };
    let text = |n: usize| m.get(n).map_or("", |g| g.as_str());
    let (dashed, delimiter, tabs) = (
        !text(1).is_empty(),
        [text(2), text(3), text(4)].concat(),
        text(6),
    );
    let ends_early = text(5).split('\n').any(|l| {
        (if dashed {
            l.trim_start_matches('\t')
        } else {
            l
        }) == delimiter
    });
    if ends_early || (!dashed && !tabs.is_empty()) {
        return cmd.to_owned();
    }
    let (start, end) = m.get(5).map_or((0, 0), |b| (b.start(), b.end()));
    format!("{}{}", &cmd[..start], &cmd[end..])
}

// The verdict of a command whose working directory is not known: its relative paths are read from `/`, so a path's own parts
// (`docs/settings/switches.json`, `cd docs/settings && ... switches.json`) still name the file. Only the tests and the refusal corpus
// enter here; a live call knows its directory and goes through `classify_at`.
#[cfg(test)]
pub(crate) fn classify(cmd: &str) -> String {
    classify_at(cmd, "/")
}

// Whether a segment writes text, or changes a file's mode, owner, time or directory alone (`NOT_TEXT`).
fn text_tool(seg: &str) -> bool {
    let head = seg.split_whitespace().next().unwrap_or_default();
    seg.contains('>') || !NOT_TEXT.contains(&head.rsplit('/').next().unwrap_or(head))
}

// PROCESS: GUARD_EDIT_STATES_REASON.shell_route
// PROCESS: EVERYTHING_RUNS_THROUGH_MAKE.shell_guard_write
// What the shell walk makes of a command's writes - a redirect, `sed -i`, `perl -i`, `tee`, `cp`, `mv`, `install`, through the command's
// own `cd`s - judged by the one guard file list (`guard_file_hooks::held`): None where the shell writes a guard file, else the Python
// programs the walk (`targets`) read, each marked where the guard files it names all land in scratch. The Python patterns skip a marked
// one and read the rest as code alone.
//
// The shell writes one where a write of the walk lands on it, or where a pattern over `clean` (the command, its quotes and heredoc
// bodies blanked) hits a write the walk did not place in scratch. The walk reads a command at its head, so those patterns still judge
// what it cannot see (`find -exec sed -i`), and they hit too much: a `settings.json` in a scratch directory, a suite written after a
// `cd` into `tests/hooks`, a guard file's name written in scratch.
fn walked_write(cmd: &str, clean: &str, targets: &[Target]) -> Option<Vec<(String, bool)>> {
    // A program that the walk judged a read writes nothing, whatever directory it stands in; a writer is judged by where it stands and by
    // the files its body names. Two things can make a path that looks like scratch a tree's: a `CDPATH`, which can carry a `cd` out of
    // scratch and which the walk resolves only where the disk shows it, and a `worktree add`, which makes a project's worktree in scratch
    // before any pointer on disk shows it. A command naming either (`kept`) is judged by the guard files' names alone, wherever they land.
    let words: Vec<&str> = cmd.split_whitespace().collect();
    let kept = cmd.contains("CDPATH") || words.windows(2).any(|w| w == ["worktree", "add"]);
    // in a `kept` command, a write the walk leaves unplaced, as after a `cd` under a `CDPATH` it cannot resolve, is judged by the names
    // its segment holds, read from `/` as `classify` reads a command whose directory is unknown
    let unplaced = |t: &Target| {
        t.path.is_none()
            && t.whole
                .split_whitespace()
                .any(|w| named(&format!("/{}", w.trim_matches(['"', '\'']))))
    };
    let on_guard = targets.iter().filter(|t| t.how != "read").any(|t| {
        (kept && unplaced(t) && text_tool(&t.whole))
            || t.path
                .as_deref()
                .is_some_and(|p| (held(p) || (kept && named(p))) && text_tool(&t.whole))
            || t.program.as_deref().is_some_and(|b| {
                // its literals are read where the program itself spells them, not inside another string
                let b = &interp::code(b);
                interp::program_names_guard(b, t.path.as_deref(), true)
                    || (kept && interp::program_names_named(b, t.path.as_deref()))
            })
    });
    // A guard file's name in scratch, or a name like one on a file that is none (`web/settings.json`), overrules the patterns hit by hit,
    // never for the whole command: a write beside it that the walk cannot place or see is still caught, as in
    // `cp Makefile /tmp/q/Makefile; find . -name x -exec sed -i s/a/b/ Makefile \;` or
    // `printf x > web/settings.json; F=$(ls); sed -i s/a/b/ $F/.claude/settings.json`.
    if on_guard || !scratch_hits_placed(&replace_suites(clean), targets, kept) {
        return None;
    }
    let programs = targets
        .iter()
        .filter_map(|t| {
            t.program.as_deref().map(|b| {
                let scratch =
                    !kept && interp::program_names_scratch(&interp::code(b), t.path.as_deref());
                (b.to_owned(), scratch)
            })
        })
        .collect();
    Some(programs)
}

// Whether each hit of the text patterns in `c` (the command, its quotes and heredoc bodies blanked) is a write the walk placed in
// scratch. The hit's statement is the stretch of `c` around it between two separators. It must pair with a segment of the walk whose
// writes all landed on no guard file, one of them carrying a guard file's name, and with no segment that is not so. A segment pairs with
// a statement whose words, quotes dropped, it holds in order under the same head, so the two pair however the walk renders a quoted
// word (kept, or `''`). A hit the walk did not see (in a `find -exec`) or could not place (`$F/Makefile`) pairs with no
// freed segment. A name like a guard file's on a file that is none (a `GUARD_NAMES` suffix, not `named`: `web/settings.json`) frees its
// segment too, even where `kept` leaves a guard file's own name in scratch to be judged by its name.
fn scratch_hits_placed(c: &str, targets: &[Target], kept: bool) -> bool {
    let hits: Vec<(usize, usize)> = SHELL_WRITES
        .iter()
        .flat_map(|p| p.find_iter(c).map_while(Result::ok))
        .map(|m| (m.start(), m.end()))
        .collect();
    if hits.is_empty() {
        return true;
    }
    let like = |p: &str| !named(p) && GUARD_NAMES.iter().any(|n| p.ends_with(n));
    let mut segments: Vec<(&str, bool, bool)> = Vec::new();
    for t in targets.iter().filter(|t| t.how != "read") {
        let p = t.path.as_deref();
        let (free, name) = (
            p.is_some_and(|p| !held(p)),
            p.is_some_and(|p| like(p) || (!kept && named(p))),
        );
        // the segment whole: were it cut short, a long statement would lose its last word, which is its path
        match segments.iter_mut().find(|s| s.0 == t.whole) {
            Some(s) => (s.1, s.2) = (s.1 && free, s.2 || name),
            None => segments.push((&t.whole, free, name)),
        }
    }
    let segments: Vec<(Vec<String>, bool)> = segments
        .into_iter()
        .map(|(s, free, name)| (pair_words(&replace_suites(s)), free && name))
        .collect();
    hits.into_iter().all(|(at, end)| {
        let (from, to) = statement(c, at);
        let said = pair_words(&c[from..to]);
        let pairs = |freed: bool| segments.iter().any(|(w, f)| *f == freed && holds(w, &said));
        end <= to + 1 && pairs(true) && !pairs(false)
    })
}

// The stretch of `c` holding byte `at`, between two separators, as byte offsets. A separator is `;`, a newline, `|`, `(`, `)`, a
// backquote, or an `&` that is no redirect's: the `&` of `2>&1` and of `&>` belongs to its command, as the walk reads it.
fn statement(c: &str, at: usize) -> (usize, usize) {
    let b = c.as_bytes();
    let sep = |i: usize| match b[i] {
        b';' | b'\n' | b'|' | b'(' | b')' | b'`' => true,
        b'&' => !(i > 0 && matches!(b[i - 1], b'>' | b'<')) && b.get(i + 1) != Some(&b'>'),
        _ => false,
    };
    let from = (0..at).rev().find(|&i| sep(i)).map_or(0, |i| i + 1);
    let to = (at..b.len()).find(|&i| sep(i)).unwrap_or(b.len());
    (from, to)
}

// The shell's reserved words a statement may open with, which the walk's segment, starting at its command, does not hold.
const RESERVED: [&str; 10] = [
    "then", "do", "else", "elif", "if", "while", "until", "!", "{", "}",
];

// A statement's or a segment's words for pairing the two: each `<` and `>` a word of its own, quotes dropped, a word that was only
// quotes gone, a leading reserved word skipped, and a redirect to `/dev/null` or onto a descriptor (`2>&1`, `>&2`) gone with its
// descriptor, as the walk's segment drops them.
fn pair_words(text: &str) -> Vec<String> {
    let spaced = text.replace('>', " > ").replace('<', " < ");
    let out: Vec<String> = spaced
        .split_whitespace()
        .map(|w| w.replace(['\'', '"'], ""))
        .filter(|w| !w.is_empty())
        .collect();
    let lead = out
        .iter()
        .take_while(|w| RESERVED.contains(&w.as_str()))
        .count();
    let mut kept: Vec<String> = Vec::new();
    let mut i = lead;
    while i < out.len() {
        let ops = out[i..]
            .iter()
            .take_while(|w| *w == ">" || *w == "<")
            .count();
        let dropped = out
            .get(i + ops)
            .is_some_and(|t| t == "/dev/null" || t.starts_with('&'));
        if ops > 0 && dropped {
            if kept
                .last()
                .is_some_and(|w| w.chars().all(|c| c.is_ascii_digit()))
            {
                kept.pop();
            }
            i += ops + 1;
        } else {
            kept.push(out[i].clone());
            i += 1;
        }
    }
    kept
}

// Whether a segment's words hold a statement's, in order, under the same head.
fn holds(segment: &[String], said: &[String]) -> bool {
    let mut rest = segment.iter();
    segment.first() == said.first() && said.iter().all(|w| rest.any(|s| s == w))
}

// Whether a name `clean` binds to a binary's path is run at a command position of `text` (its quotes kept, so `"$b"` is read):
// `b=~/x/l7r-guard; $b --version` runs a binary whose path stands only in the binding.
fn bound_run(clean: &str, text: &str) -> bool {
    BOUND
        .captures_iter(clean)
        .map_while(Result::ok)
        .filter_map(|c| c.get(1).map(|n| n.as_str().to_owned()))
        .any(|name| {
            hit(
                &re(&format!(r#"{POS}"?\$(?:{name}|\{{{name}\}})(?:\W|$)"#)),
                text,
            )
        })
}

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
    if guard_write(cmd, &strip_quotes(&bare), here, 0) {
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
    let names_a_file = cmd.split_whitespace().any(|w| {
        w == "-f" || w.starts_with("-f=") || w.starts_with("--file") || w.starts_with("--makefile")
    });
    // PROCESS: EVERYTHING_RUNS_THROUGH_MAKE.makefile_own
    if cmd.contains("make") && names_a_file && judged("foreign-makefile") && hit(&FOREIGN, &clean) {
        return Some("foreign-makefile".to_owned());
    }
    if cmd.contains("l7r") && judged("engine-entry-point") && hit(&ENTRY_MODULE, &clean) {
        return Some("engine-entry-point".to_owned());
    }
    // PROCESS: EVERYTHING_RUNS_THROUGH_MAKE.cargo_refused
    if cmd.contains("cargo") && judged("bare-cargo") && hit(&CARGO, &clean) {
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
    if (cmd.contains("l7r-") || cmd.contains("hamlet"))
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

// Whether the command writes a guard file from the shell: by the walk's writes, by the patterns over the text, or through an
// interpreter - a shell's body judged as a command of its own, another's by the files it names - with a `for` loop's variable read once
// for each word. `depth` counts the bodies and loops already entered.
fn guard_write(cmd: &str, clean: &str, here: &str, depth: usize) -> bool {
    let names = |text: &str| {
        GUARD_NAMES
            .iter()
            .chain(&SOURCE_NAMES)
            .any(|n| text.contains(n))
    };
    // a script file's guard files are named in its text, not in the command, so a Python command that names none is walked for them; the
    // one walk is read for both questions, since it is the dearest reading of the command
    let named_here = names(cmd);
    if !named_here && !cmd.contains("python") {
        return false;
    }
    let home = std::env::var("HOME").unwrap_or_default();
    // a Python program that writes is a write where the shell stands, whether it comes from `-c`, from stdin or from a script file
    let Walk { targets, .. } = walk_scripts(cmd, Some(here), "", &home);
    if !named_here
        && !targets
            .iter()
            .any(|t| t.program.as_deref().is_some_and(names))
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
    let raw = replace_suites(&raw);
    let inner =
        |body: &str| guard_write(body, &strip_quotes(&strip_heredocs(body)), here, depth + 1);
    let deeper = || {
        depth < interp::DEPTH
            && (interp::bodies(cmd).iter().any(|(shell, body)| {
                if *shell {
                    inner(body)
                } else {
                    interp::program_names_guard(body, Some(here), false)
                }
            }) || interp::loop_expansions(cmd).iter().any(|e| inner(e)))
    };
    PY_WRITES.iter().any(|p| p.is_match(&raw)) || write_via_name(&raw) || deeper()
}

// PROCESS: GUARD_EDIT_STATES_REASON.makefile_permit_only
// Whether the command writes the root Makefile of a checkout, which no trailing comment passes: a write the walk places on it, a
// Python program that names it and writes, or either inside a shell's body or a `for` loop. Only a write placed on that very file
// counts: one the walk cannot place (`$F/Makefile`, a `find -exec`) keeps the comment, since the refusal it answers may be a fault.
fn writes_root_makefile(cmd: &str, here: &str, depth: usize) -> bool {
    if !cmd.contains("Makefile") && !cmd.contains("python") {
        return false;
    }
    let root = |p: &str| p.ends_with("/Makefile") && held(p) && root_makefile(p);
    let home = std::env::var("HOME").unwrap_or_default();
    let Walk { targets, .. } = walk_scripts(cmd, Some(here), "", &home);
    let placed = targets.iter().filter(|t| t.how != "read").any(|t| {
        let at = t.path.as_deref();
        t.program.as_deref().map_or_else(
            || at.is_some_and(|p| root(p) && text_tool(&t.whole)),
            |b| interp::program_names(&interp::code(b), at, true, false, &root).is_some(),
        )
    });
    let inner = |body: &str| writes_root_makefile(body, here, depth + 1);
    placed
        || (depth < interp::DEPTH
            && (interp::bodies(cmd).iter().any(|(shell, body)| {
                if *shell {
                    inner(body)
                } else {
                    interp::program_names(body, Some(here), false, false, &root).is_some()
                }
            }) || interp::loop_expansions(cmd).iter().any(|e| inner(e))))
}

// `cmd` with heredoc bodies and quoted strings replaced by spaces of the same length, so a match in it sits at the same offset in the raw text.
fn masked(cmd: &str) -> String {
    let blank = |text: &str, spans: Vec<(usize, usize)>| {
        let mut bytes = text.as_bytes().to_vec();
        for (at, end) in spans {
            bytes[at..end].fill(b' ');
        }
        String::from_utf8_lossy(&bytes).into_owned()
    };
    let heredocs = MASK_HEREDOC
        .find_iter(cmd)
        .map_while(Result::ok)
        .map(|m| (m.start(), m.end()))
        .collect();
    let text = blank(cmd, heredocs);
    let quotes = mask_quotes(&text)
        .into_iter()
        .map(|(at, end)| (at, end + 1))
        .collect();
    blank(&text, quotes)
}

// The quoted strings `masked` blanks, each as the bytes of its opening and its closing quote: shape's `quoted_spans`, but a quote just
// after `-c ` or `-c\t` opens none, and the reading goes on from the character after it. This is a scan rather than the pattern
// `(?s)(?<!-c )(?<!-c\t)(["'])(?:\\.|(?!\1).)*\1`, whose strings it finds: the pattern can take a backslash alone or with the character
// after it, so a quote that nothing closes, with n backslashes after it, costs 2^n readings, and forty of them held the guard past
// 10 s. The scan is one pass of the text, and one more from each quote a `-c` passes over. A test in `tests.rs` holds the two equal on
// every text of up to 5 pieces.
fn mask_quotes(text: &str) -> Vec<(usize, usize)> {
    let after_dash_c =
        |at: usize| at >= 3 && matches!(&text.as_bytes()[at - 3..at], b"-c " | b"-c\t");
    let (mut spans, mut from) = (Vec::new(), 0);
    'read: loop {
        for (at, end) in quoted_spans(&text[from..]) {
            let (at, end) = (from + at, from + end);
            if after_dash_c(at) {
                from = at + 1;
                continue 'read;
            }
            spans.push((at, end));
        }
        return spans;
    }
}

// The text after the invocation split at its first unquoted separator: (segment, rest).
fn split_segment(tail: &str) -> (&str, &str) {
    let bytes = tail.as_bytes();
    let (mut i, mut quote) = (0, 0_u8);
    while i < bytes.len() {
        let ch = bytes[i];
        if quote != 0 {
            if ch == b'\\' && quote == b'"' {
                i += 2;
                continue;
            }
            if ch == quote {
                quote = 0;
            }
        } else if ch == b'"' || ch == b'\'' {
            quote = ch;
        } else if ch == b'\\' {
            i += 2;
            continue;
        } else if matches!(ch, b';' | b'\n' | b')' | b'|')
            || (ch == b'&' && (bytes.get(i + 1) == Some(&b'&') || i == 0 || bytes[i - 1] != b'>'))
        {
            return tail.split_at(i);
        }
        i += 1;
    }
    (tail, "")
}

// Shell-ish word split: (raw word, its unquoted value).
fn words(seg: &str) -> Vec<(String, String)> {
    let chars: Vec<char> = seg.chars().collect();
    let (len, mut start, mut out) = (chars.len(), 0, Vec::new());
    while start < len {
        while start < len && matches!(chars[start], ' ' | '\t') {
            start += 1;
        }
        if start >= len {
            break;
        }
        let (mut end, mut quote, mut buf) = (start, None, String::new());
        while end < len && (quote.is_some() || !matches!(chars[end], ' ' | '\t')) {
            let c = chars[end];
            match quote {
                Some(q) if c == q => quote = None,
                None if c == '"' || c == '\'' => quote = Some(c),
                _ => buf.push(c),
            }
            end += 1;
        }
        out.push((chars[start..end].iter().collect(), buf));
        start = end;
    }
    out
}

// One token of a recipe's arguments.
#[derive(Clone, Debug, PartialEq, Eq)]
enum Token {
    Args,
    Or(String),
    If(String, String),
    Literal(String),
}

// Each target's recipe lines, comments left out.
fn recipes(text: &str) -> Vec<(String, Vec<String>)> {
    let (mut out, mut current): (Vec<(String, Vec<String>)>, Option<usize>) = (Vec::new(), None);
    for line in text.split('\n') {
        if let Some(rest) = line.strip_prefix('\t') {
            let body = rest.trim();
            if let Some(at) = current
                .filter(|_| !body.is_empty() && !body.starts_with('#') && !body.starts_with(": \""))
            {
                out[at].1.push(body.to_owned());
            }
        } else if let Some(name) = target_name(line).filter(|_| !line.contains(": export")) {
            let at = out.iter().position(|(t, _)| *t == name);
            current = Some(at.unwrap_or(out.len()));
            if at.is_none() {
                out.push((name.to_owned(), Vec::new()));
            }
        } else if !line.starts_with('#') {
            current = None;
        }
    }
    out
}

// The target a Makefile line opens, as the pattern `^([a-z][\w-]*):(?!=)` finds it. It is a scan because the Makefile's every line is
// asked, over a thousand of them for each entry point judged.
fn target_name(line: &str) -> Option<&str> {
    let (name, rest) = line.split_once(':')?;
    let word = |c: char| c.is_alphanumeric() || matches!(c, '_' | '-');
    (name.starts_with(|c: char| c.is_ascii_lowercase())
        && name.chars().all(word)
        && !rest.starts_with('='))
    .then_some(name)
}

fn group(pattern: &Regex, text: &str) -> Option<String> {
    Some(pattern.captures(text).ok()??.get(1)?.as_str().to_owned())
}

type Table = BTreeMap<String, Vec<(String, Vec<Token>)>>;

// Module to (target, recipe tokens) for every one-line `$(RUN).<module>` recipe, and for a `$(SWITCH)` one as `switches`.
fn wrapped_modules(text: &str) -> Table {
    let mut out: Table = BTreeMap::new();
    for (target, lines) in recipes(text) {
        let [only] = &lines[..] else {
            continue;
        };
        let line = only.trim_start_matches('@');
        let (module, rest) = if let Some(rest) = line.strip_prefix("$(SWITCH)") {
            ("switches".to_owned(), rest.to_owned())
        } else if let Ok(Some(m)) = RUN_LINE.captures(line) {
            (
                m.get(1).map_or("", |g| g.as_str()).to_owned(),
                m.get(2).map_or("", |g| g.as_str()).to_owned(),
            )
        } else {
            continue;
        };
        let tokens = RECIPE_ARG
            .captures_iter(&rest)
            .map_while(Result::ok)
            .map(|a| {
                let at = |n: usize| a.get(n).map_or("", |g| g.as_str()).to_owned();
                if a.get(1).is_some() {
                    Token::Or(at(1))
                } else if a.get(3).is_some() {
                    Token::If(at(3), at(4))
                } else if a.get(5).is_some() {
                    Token::Literal(at(5))
                } else {
                    Token::Args
                }
            })
            .collect();
        out.entry(module).or_default().push((target, tokens));
    }
    out
}

// The `VAR=value` assignments that reproduce `args` through `tokens`, or None.
fn lay(args: &[String], tokens: &[Token]) -> Option<Vec<String>> {
    let (mut out, mut i) = (Vec::new(), 0);
    for token in tokens {
        let arg = args.get(i);
        match token {
            Token::Literal(l) => {
                if arg != Some(l) {
                    return None;
                }
                i += 1;
            }
            Token::Or(var) => {
                if let Some(a) = arg.filter(|a| !a.starts_with('-')) {
                    out.push(format!("{var}={a}"));
                    i += 1;
                }
            }
            Token::If(var, flag) => {
                if arg == Some(flag) {
                    out.push(format!("{var}=1"));
                    i += 1;
                }
            }
            Token::Args => {
                let rest = &args[i..];
                i = args.len();
                if !rest.is_empty() {
                    if rest.iter().any(|r| r.contains(['"', '\'', '$', '`'])) {
                        return None;
                    }
                    out.push(format!("ARGS=\"{}\"", rest.join(" ")));
                }
            }
        }
    }
    (i == args.len()).then_some(out)
}

// The Makefile of the tree the command runs in, walking up from `cwd`, else this tree's own.
fn makefile_for(cwd: &str, tree: &Path) -> String {
    let start = if cwd.is_empty() {
        None
    } else {
        Path::new(cwd).canonicalize().ok()
    };
    let found = start
        .as_deref()
        .into_iter()
        .flat_map(Path::ancestors)
        .map(|d| d.join("Makefile"))
        .find(|f| f.is_file());
    std::fs::read_to_string(found.unwrap_or_else(|| tree.join("Makefile"))).unwrap_or_default()
}

// PROCESS: EVERYTHING_RUNS_THROUGH_MAKE.entry_point_rewritten
// The make target an engine entry point becomes, or why not.
pub fn wrapped(cmd: &str, makefile: &str) -> Result<String, String> {
    let view = masked(cmd);
    let Ok(Some(found)) = ENTRY_RUN.captures(&view) else {
        return Err("no engine entry point".to_owned());
    };
    let (start, end) = found.get(0).map_or((0, 0), |w| (w.start(), w.end()));
    let module = found.get(1).map_or("", |g| g.as_str());
    let (head, tail) = (&cmd[..start], &cmd[end..]);
    let (seg, rest) = split_segment(tail);
    let body = seg.trim_end();
    let ending = &seg[body.len()..];
    let (mut args, mut redirs) = (Vec::new(), Vec::new());
    for (raw, w) in words(body) {
        if hit(&REDIR, &w) {
            redirs.push(raw);
        } else if raw != w {
            return Err(format!("the quoted argument {raw}"));
        } else {
            args.push(w);
        }
    }
    let table = wrapped_modules(makefile);
    let Some(entries) = table.get(module) else {
        let listed: Vec<String> = table
            .iter()
            .flat_map(|(m, list)| {
                list.iter()
                    .map(move |(t, _)| format!("`{m}` -> `make {t}`"))
            })
            .collect();
        return Err(format!(
            "no make target wraps `l7r.diagram.{module}` (wrapped: {})",
            listed.join(", ")
        ));
    };
    for (target, tokens) in entries {
        if let Some(laid) = lay(&args, tokens) {
            let mut out = format!("{head}make {target}");
            for value in &laid {
                out.push(' ');
                out.push_str(value);
            }
            if !redirs.is_empty() {
                out.push(' ');
                out.push_str(&redirs.join(" "));
            }
            return Ok(format!("{out}{ending}{rest}"));
        }
    }
    Err(format!(
        "`make {}` cannot carry these arguments",
        entries[0].0
    ))
}

fn block(rule: &str, reason: &str, instead: &str) -> String {
    format!("BLOCKED: {reason}\n\nRun this instead:  {instead}\n\nIf this fired on correct work, it is a bug in the hook: end the command with  # GUARD_EDIT_OK: {rule} <reason, 2+ words>  (keep the name).")
}

fn rewrite(input: &Value, command: &str, context: String) -> Vec<Answer> {
    let mut updated = input.clone();
    updated["command"] = json!(command);
    vec![Answer::Rewrite(updated), Answer::Notice(context)]
}

// PROCESS: GUARD_EDIT_STATES_REASON.makefile_permit_only
const MAKEFILE_COMMENT: &str = "BLOCKED: a shell write of the root Makefile, which no GUARD_EDIT_OK comment passes.\n\nRun this instead:  make guard-edit FILE=Makefile WHY=\"<reason>\", then the Edit tool; run the rest of the command, if any, without the Makefile write.";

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
    match verdict.as_str() {
        "guard-edit-ok" => {
            // PROCESS: GUARD_EDIT_STATES_REASON.makefile_permit_only
            // asked before the reason, so that a bare comment is not told to add one that is then refused
            if writes_root_makefile(cmd, &start, 0) {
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
        "foreign-makefile" => refuse(&verdict, "a make driven by a named makefile. This project's targets are in its own Makefile.", "make <target>   (from the repository root)"),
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
            vec![Answer::Refuse(String::from("BLOCKED: a GUARD FILE written from a shell command.\n\nRun this instead:  make guard-edit FILE=<the guard file> WHY=\"<reason>\", then the Edit tool; or the same command ending in a trailing comment:  <command>  # GUARD_EDIT_OK: <reason, 2+ words>  - a marker INSIDE the text written does not count. The root Makefile takes the first alone. docs/settings/work-budget.json takes the comment alone, and never for a figure: that is written by `make budget-change PHASE=<stage> TO=<ops> WORDS=\"<the GM's words>\"` (a first budget: `make budget-set`, its arguments in `make help`)"))]
        }
        _ => Vec::new(),
    }
}

fn decide(event: &Event, session: &Session) -> Vec<Answer> {
    let here = std::env::current_dir().unwrap_or_default();
    let tree =
        std::env::var("L7R_GUARD_TREE").map_or_else(|_| here.clone(), l7r_base::kept_tree::files);
    judge(event, session, &Ctx { tree, here })
}

#[cfg(test)]
mod tests;
