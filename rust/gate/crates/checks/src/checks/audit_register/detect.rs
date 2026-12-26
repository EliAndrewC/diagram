// What a delta adds that owes an audit entry, read off two snapshots of the tree: the merge base, and the tree as it stands (or a commit,
// for the replay over past landings). There are five kinds, each a test on paths or names, never on prose, because a check that fires on
// correct work teaches a session to escape every check:
//
// - a GUARD MODULE: a file `rust/guard/src/guards/<name>_hooks.rs` or `_gate.rs`, or the same in the guard's other crates
//   (`l7r_paths::guard_files::MODULE_DIRS`), that git lists as added against the base. A rename (`git diff -M`) is no addition, and a
//   submodule of a guard (`<name>_hooks/x.rs`) belongs to its guard;
// - a NUMERIC CONSTANT: a module-level `const NAME: <integer, float or Duration type> =` in the tooling (`CONST_SCOPE`) whose name reads as
//   a threshold's or a knob's (`THRESHOLD_WORDS`, but not a unit's words alone) and is declared nowhere in that scope at the base. Only a
//   line at column 0 is read, so a constant inside a function, an `impl` or an inline `#[cfg(test)]` module is not, and neither is a test
//   file's (`in_const_scope`). Because the name is looked for in the whole scope, a constant moved between files adds nothing; the price is
//   that a new threshold is missed where its name already stands elsewhere;
// - a MAKE TARGET newly in the gate or landing chain: one reached from `CHAIN`'s roots through prerequisites and `$(MAKE) <target>` calls
//   in recipes, to any depth, in the Makefile as it stands and not at the base. An old target newly wired into the chain counts too;
// - an AGENT FILE: `.claude/agents/<name>.md` added against the base;
// - a LANDING STEP, in one of three forms. A push check or a landing gate is newly named where `STEPS` says they are named, or a landing
//   phase in any file of the landing crates (`landing_phases`). A landing refusal, which has no name, is counted (`REFUSALS`). A LANDING
//   SCRIPT is a shell script newly named by a landing recipe (`LANDING_TARGETS`), by a Makefile variable such a recipe expands, by the
//   push's own scripts (`LANDING_SCRIPTS`), or by a script that one of these names in its turn (`detect/scripts.rs`). New is judged over all
//   of them together, so a call moved from a recipe into the push's script adds nothing.
//
// Three known misses: a landing phase named through a constant or a variable; a script named through a variable that no plain loop binds
// (`$1`, a command's output); and what `l7r-gate land` runs, whose gates `STEPS` reads. One known false fire: a script that a landing
// script only mentions (a message's `run scripts/x.sh`) reads as called.

use std::collections::{BTreeMap, BTreeSet, VecDeque};
use std::path::Path;
use std::process::Command;

// PROCESS: MECHANISM_ARRIVES_WITH_AUDIT.chain_target
// The gate and landing chain's roots: what every landing runs (`make land` -> `make done` -> `make quick`, `make static`,
// `make hooks-test`; a builder's `make closing-checks`; `make land-tooling`, `make land-batch`).
pub(super) const CHAIN: [&str; 8] = [
    "done",
    "quick",
    "static",
    "hooks-test",
    "closing-checks",
    "land",
    "land-batch",
    "land-tooling",
];

// PROCESS: MECHANISM_ARRIVES_WITH_AUDIT.threshold_constant
// The scope whose numeric constants are read: the guard, the gate, the browser and the embedder, whose waits, caps, retries and bundle
// sizes cost a session time or tokens. The engine's crates (`rust/building_maps`, `rust/phases`, `rust/parked`) are left out: their numbers that
// pass the word filter are drawing rules (`MIN_TURN_DEG`, `GATE_MAX_FT`), held by the research claims and `make tunables`, and no cost of
// the process.
const CONST_SCOPE: [&str; 4] = ["rust/guard/", "rust/gate/", "rust/browser/", "rust/embed/"];

// The types a threshold constant is declared with: the integers, the floats and `Duration`.
const NUMERIC: [&str; 15] = [
    "u8", "u16", "u32", "u64", "u128", "usize", "i8", "i16", "i32", "i64", "i128", "isize", "f32",
    "f64", "Duration",
];

// PROCESS: MECHANISM_ARRIVES_WITH_AUDIT.threshold_constant
// The words of a threshold's or a knob's name; one `_`-separated part of it is enough. They were chosen by reading the scope's constants:
// they keep the caps, floors, budgets, waits, ages, rounds and counts (`CAP_TOKENS`, `POLL_CHECK_S`, `STATIC_RUNS_A_TASK`,
// `PLAN_ROUND_CAP`, `FREE_PCT`) and drop the display sizes and fixed facts (`LARGEST`, `SHOWN`, `CHUNK`, `SIGTERM`, `DAY`). A doubtful word
// is left out, since a miss is cheaper than a false fire.
const THRESHOLD_WORDS: [&str; 43] = [
    "CAP",
    "MAX",
    "MIN",
    "LIMIT",
    "CEILING",
    "FLOOR",
    "BUDGET",
    "THRESHOLD",
    "PCT",
    "PERCENT",
    "RATIO",
    "SLACK",
    "LEEWAY",
    "TIMEOUT",
    "WAIT",
    "IDLE",
    "STALE",
    "STALL",
    "AGE",
    "FRESH",
    "EVERY",
    "RETRIES",
    "TRIES",
    "ROUNDS",
    "ROUND",
    "S",
    "MS",
    "SECS",
    "SECONDS",
    "MINUTES",
    "HOURS",
    "DAYS",
    "GB",
    "MB",
    "BYTES",
    "TOKENS",
    "KEEP",
    "KEPT",
    "CHARS",
    "WORDS",
    "RUNS",
    "N",
    "BAR",
];

// The words of a unit's name: a constant named by these alone (`GB`, `DAY_MICROS`, `SECONDS_A_DAY`) is a conversion, not a knob.
const UNIT_WORDS: [&str; 22] = [
    "A", "PER", "B", "KB", "MB", "GB", "TB", "NS", "MS", "S", "SECS", "SECOND", "SECONDS",
    "MINUTE", "MINUTES", "HOUR", "HOURS", "DAY", "DAYS", "WEEK", "MICROS", "NANOS",
];

// Is `name` a threshold's or a knob's, by its words?
pub(super) fn is_threshold(name: &str) -> bool {
    let parts: Vec<&str> = name.split('_').collect();
    parts.iter().any(|p| THRESHOLD_WORDS.contains(p))
        && !parts.iter().all(|p| UNIT_WORDS.contains(p))
}

// One thing the delta adds that owes an entry: its kind, the name an entry's `covers:` line gives it, and the file adding it, or `""` where
// no one file does. The refusal names the file, by which the lane finds the change to blame.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord)]
pub(super) struct Item {
    pub(super) kind: &'static str,
    pub(super) name: String,
    pub(super) file: String,
}

// Where the delta's far end is read: the working tree (dirty and untracked files counted), or a commit (the replay).
pub(super) enum Head<'a> {
    Tree,
    Rev(&'a str),
}

fn git(root: &Path, args: &[&str]) -> String {
    l7r_os::spawn::output(Command::new("git").arg("-C").arg(root).args(args))
        .ok()
        .filter(|o| o.status.success())
        .map(|o| String::from_utf8_lossy(&o.stdout).into_owned())
        .unwrap_or_default()
}

// PROCESS: MECHANISM_ARRIVES_WITH_AUDIT.guard_module
// Is `path` a guard module, as the module doc says?
pub(super) fn is_guard_module(path: &str) -> bool {
    let dirs = l7r_paths::guard_files::MODULE_DIRS;
    let Some(file) = dirs.iter().find_map(|dir| path.strip_prefix(dir)) else {
        return false;
    };
    !file.contains('/') && (file.ends_with("_hooks.rs") || file.ends_with("_gate.rs"))
}

// Does `name` end in `.md`, in any case?
pub(super) fn is_markdown(name: &str) -> bool {
    Path::new(name)
        .extension()
        .is_some_and(|e| e.eq_ignore_ascii_case("md"))
}

// PROCESS: MECHANISM_ARRIVES_WITH_AUDIT.agent_file
// Is `path` an agent file?
pub(super) fn is_agent(path: &str) -> bool {
    path.strip_prefix(".claude/agents/")
        .is_some_and(|f| !f.contains('/') && is_markdown(f))
}

// Is `path` a non-test Rust file of the constants' scope?
pub(super) fn in_const_scope(path: &str) -> bool {
    let tests = path
        .split('/')
        .any(|seg| seg == "tests" || seg == "testkit")
        || path.ends_with("/tests.rs")
        || path.ends_with("_tests.rs")
        || path.ends_with("/testkit.rs");
    Path::new(path)
        .extension()
        .is_some_and(|e| e.eq_ignore_ascii_case("rs"))
        && CONST_SCOPE.iter().any(|s| path.starts_with(s))
        && !tests
}

// The NAME a line declares as a module-level numeric constant, or None.
pub(super) fn const_name(line: &str) -> Option<&str> {
    let mut rest = line;
    if let Some(after) = rest.strip_prefix("pub") {
        rest = match after.strip_prefix('(') {
            Some(vis) => vis.split_once(')')?.1,
            None => after,
        };
        rest = rest.strip_prefix(' ')?;
    }
    let rest = rest.strip_prefix("const ")?;
    let (name, ty) = rest.split_once(':')?;
    let name = name.trim();
    let ty = ty.split_once('=')?.0.trim();
    let upper = name.starts_with(|c: char| c.is_ascii_uppercase())
        && name
            .chars()
            .all(|c| c.is_ascii_uppercase() || c.is_ascii_digit() || c == '_');
    (upper && NUMERIC.contains(&ty) && is_threshold(name)).then_some(name)
}

// The targets a rule line names and what follows its colon (its help cut), or None: a comment, an indented line, an assignment
// and a target-specific variable (no prerequisites, and no recipe follows it) are no rule line.
fn rule(line: &str) -> Option<(Vec<&str>, &str)> {
    if line.starts_with('#') || line.starts_with(' ') {
        return None;
    }
    let (left, right) = line.split_once(':')?;
    let names: Vec<&str> = left.split_whitespace().collect();
    let plain = |n: &&str| {
        !n.starts_with('.')
            && n.chars()
                .all(|c| c.is_ascii_alphanumeric() || "_-".contains(c))
    };
    if names.is_empty()
        || !names.iter().all(plain)
        || right.starts_with('=')
        || right.starts_with(':')
    {
        return None;
    }
    let right = right.split_once("##").map_or(right, |(r, _)| r);
    let word = right.split_whitespace().next().unwrap_or_default();
    (!right.contains('=') && !["export", "unexport", "override", "private"].contains(&word))
        .then_some((names, right))
}

// The targets a Makefile's rule lines define, and each one's edges: its prerequisites and the targets its recipe runs by `$(MAKE)`.
pub(super) fn make_graph(text: &str) -> Vec<(String, Vec<String>)> {
    let mut rules: Vec<(String, Vec<String>)> = Vec::new();
    let mut current: Vec<usize> = Vec::new();
    for line in text.lines() {
        if let Some(recipe) = line.strip_prefix('\t') {
            let called = make_calls(recipe);
            for &at in &current {
                rules[at].1.extend(called.iter().cloned());
            }
            continue;
        }
        if line.trim().is_empty() {
            continue;
        }
        current.clear();
        let Some((names, right)) = rule(line) else {
            continue;
        };
        let prereqs: Vec<String> = right
            .split_whitespace()
            .filter(|w| !w.starts_with('$') && !w.starts_with('|'))
            .map(str::to_owned)
            .collect();
        for name in names {
            let at = rules
                .iter()
                .position(|(n, _)| n == name)
                .unwrap_or_else(|| {
                    rules.push((name.to_owned(), Vec::new()));
                    rules.len() - 1
                });
            rules[at].1.extend(prereqs.iter().cloned());
            current.push(at);
        }
    }
    rules
}

// The targets a recipe line runs by `$(MAKE)`: the words after it up to a shell separator, its options and assignments passed over.
fn make_calls(recipe: &str) -> Vec<String> {
    let mut out = Vec::new();
    for (_, after) in recipe
        .match_indices("$(MAKE)")
        .map(|(at, m)| (at, &recipe[at + m.len()..]))
    {
        let end = after.find(|c| ";|&),".contains(c)).unwrap_or(after.len());
        for word in after[..end].split_whitespace() {
            if word.starts_with('-')
                || word.contains('=')
                || word.contains('$')
                || word.contains('"')
            {
                continue;
            }
            out.push(word.to_owned());
        }
    }
    out
}

// Every target `CHAIN`'s roots reach in `text`, the roots among them.
pub(super) fn chain_reach(text: &str) -> BTreeSet<String> {
    let graph = make_graph(text);
    let mut seen: BTreeSet<String> = BTreeSet::new();
    let mut todo: VecDeque<String> = CHAIN.iter().map(|s| (*s).to_owned()).collect();
    while let Some(name) = todo.pop_front() {
        if !seen.insert(name.clone()) {
            continue;
        }
        for (_, edges) in graph.iter().filter(|(n, _)| *n == name) {
            todo.extend(edges.iter().cloned());
        }
    }
    let defined: BTreeSet<&str> = graph.iter().map(|(n, _)| n.as_str()).collect();
    seen.retain(|n| defined.contains(n.as_str()));
    seen
}

// PROCESS: MECHANISM_ARRIVES_WITH_AUDIT.delta_alone
// The paths `head` adds against `base` (renames not counted), of the guard modules and agent files.
fn added_paths(root: &Path, base: &str, head: &Head<'_>) -> Vec<String> {
    // `-M`: a renamed module is listed `R`, not `A`, so a rename adds nothing
    let mut args = vec!["diff", "-M", "--name-status", base];
    if let Head::Rev(rev) = head {
        args.push(rev);
    }
    args.extend(["--", "rust/guard", ".claude/agents"]);
    let mut added: Vec<String> = git(root, &args)
        .lines()
        .filter_map(|l| l.strip_prefix("A\t"))
        .map(str::to_owned)
        .collect();
    if let Head::Tree = head {
        added.extend(l7r_base::untracked::under(
            root,
            &["rust/guard", ".claude/agents"],
        ));
    }
    added.retain(|p| is_guard_module(p) || is_agent(p));
    added
}

// The module-level numeric constant names of the scope at `rev` (None: the working tree, untracked files too), each with the first
// file declaring it.
fn scope_consts(root: &Path, rev: Option<&str>) -> BTreeMap<String, String> {
    // the scope's files are listed first, since only the paths tell which are tests, and the kept ones alone are grepped
    let listed = match rev {
        Some(rev) => git(
            root,
            &[
                "ls-tree",
                "-r",
                "--name-only",
                rev,
                "--",
                CONST_SCOPE[0],
                CONST_SCOPE[1],
                CONST_SCOPE[2],
                CONST_SCOPE[3],
            ],
        ),
        None => l7r_base::untracked::with_tracked(root, &CONST_SCOPE)
            .unwrap_or_default()
            .join("\n"),
    };
    let kept: Vec<&str> = listed
        .lines()
        .filter(|p| in_const_scope(p) && (rev.is_some() || root.join(p).is_file()))
        .collect();
    if kept.is_empty() {
        return BTreeMap::new();
    }
    let mut args = vec!["grep", "-I", "--no-color"];
    if rev.is_none() {
        args.push("--untracked");
    }
    args.extend(["-E", "^(pub(\\([^)]*\\))? )?const [A-Z][A-Z0-9_]*:"]);
    args.extend(rev);
    args.push("--");
    args.extend(kept);
    const_files(&git(root, &args), rev)
}

// `git grep`'s `<path>:<line>` lines (`<rev>:<path>:<line>` at a revision) read: each numeric constant's name, with the first
// path declaring it.
pub(super) fn const_files(out: &str, rev: Option<&str>) -> BTreeMap<String, String> {
    let mut found = BTreeMap::new();
    for line in out.lines() {
        let line = rev
            .and_then(|r| line.strip_prefix(r)?.strip_prefix(':'))
            .unwrap_or(line);
        let Some((path, text)) = line.split_once(':') else {
            continue;
        };
        if let Some(name) = const_name(text) {
            found
                .entry(name.to_owned())
                .or_insert_with(|| path.to_owned());
        }
    }
    found
}

// `path` at `rev` (None: the working tree's).
fn file_at(root: &Path, rev: Option<&str>, path: &str) -> String {
    match rev {
        Some(rev) => git(root, &["show", &format!("{rev}:{path}")]),
        None => std::fs::read_to_string(root.join(path)).unwrap_or_default(),
    }
}

// The Makefile at `rev` (None: the working tree), its pieces with it.
fn makefile_at(root: &Path, rev: Option<&str>) -> String {
    l7r_text::makefile::text_by(|path| Ok::<_, std::convert::Infallible>(file_at(root, rev, path)))
        .unwrap_or_default()
}

// PROCESS: MECHANISM_ARRIVES_WITH_AUDIT.landing_step
// Where the landing steps named in one table are written, the text that opens a step's name there, and the kind: the push's checks table
// (`Row("<name>"`) and the gate scripts the landing's first pass runs (`GATES`, every quoted name of its list, on however many lines). Its
// phases stand in no table and are read apart (`landing_phases`).
const STEPS: [(&str, &str, &str); 2] = [
    (
        "rust/gate/crates/cohort/src/push.rs",
        "Row(\"",
        "push check",
    ),
    (
        "rust/gate/crates/land_run/src/cheap.rs",
        "const GATES",
        "landing gate",
    ),
];

// The step names `text` holds after `opener`: the name a quote-ended opener opens, or every quoted name of the list an opener declares.
pub(super) fn step_names(text: &str, opener: &str) -> BTreeSet<String> {
    if opener.ends_with('"') {
        return text
            .lines()
            .filter_map(|l| l.split_once(opener))
            .filter_map(|(_, after)| after.split('"').next())
            .map(str::to_owned)
            .collect();
    }
    text.split(opener).skip(1).flat_map(listed).collect()
}

// The quoted names of the list `declared` opens with, up to its `];`: rustfmt writes a list past its line's width a name a line. A
// comment among them is no name.
fn listed(declared: &str) -> Vec<String> {
    let mut out = Vec::new();
    for line in declared.lines() {
        let code = line.split("//").next().unwrap_or(line);
        let names = code.split("];").next().unwrap_or(code);
        out.extend(names.split('"').skip(1).step_by(2).map(str::to_owned));
        if code.contains("];") {
            break;
        }
    }
    out
}

// PROCESS: MECHANISM_ARRIVES_WITH_AUDIT.landing_step
// The landing's phases at `rev` (None: the working tree, untracked files too), each with the first file naming it: every
// `.phase("<name>"` and `.phase_line("<name>"` in the non-test files of the crates `rust/gate/crates/land*`. Any file of them can write a
// phase, so they are read together, and a phase moved between them adds nothing.
fn landing_phases(root: &Path, rev: Option<&str>) -> BTreeMap<String, String> {
    let mut args = vec!["grep", "-I", "-l", "--no-color"];
    if rev.is_none() {
        args.push("--untracked");
    }
    args.extend(["-E", "\\.phase(_line)?\\("]);
    args.extend(rev);
    args.extend(["--", "rust/gate/crates/land*"]);
    let mut out = BTreeMap::new();
    for line in git(root, &args).lines() {
        let path = rev
            .and_then(|r| line.strip_prefix(r)?.strip_prefix(':'))
            .unwrap_or(line);
        if in_const_scope(path) {
            for name in phase_names(&file_at(root, rev, path)) {
                out.entry(name).or_insert_with(|| path.to_owned());
            }
        }
    }
    out
}

// The phases `text` names, the name on its call's line or on the next, where rustfmt breaks a long call. A comment names none.
fn phase_names(text: &str) -> Vec<String> {
    let code: Vec<&str> = text
        .lines()
        .map(|l| l.split("//").next().unwrap_or(l))
        .collect();
    let code = code.join("\n");
    [".phase(", ".phase_line("]
        .iter()
        .flat_map(|call| code.split(call).skip(1))
        .filter_map(|after| after.trim_start().strip_prefix('"')?.split('"').next())
        .map(str::to_owned)
        .collect()
}

// PROCESS: MECHANISM_ARRIVES_WITH_AUDIT.landing_step
// The landing's unnamed refusals. `make land` refuses through `stops.push(`, in its first pass (`cheap.rs`) and, before that pass, where a
// carry-over is unfinished (`unfinished.rs`). A call has no name of its own, so the calls are counted: the k-th in `cheap.rs` is the item
// `landing refusal land/cheap.rs #k`, and a delta that raises the count adds the new numbers.
//
// Each file stands beside the name its items carry. That name is not the file's path, because the audit entries' `covers:` lines hold it.
const REFUSALS: ([(&str, &str); 2], &str) = (
    [
        ("rust/gate/crates/land_run/src/cheap.rs", "land/cheap.rs"),
        (
            "rust/gate/crates/land_base/src/unfinished.rs",
            "land/unfinished.rs",
        ),
    ],
    "stops.push(",
);

// The landing's files that moved between crates, each with its path before the move: a base from before the move holds them there, so it is
// read there, or every step and refusal they name would read as new at the first landing after it.
const MOVED: [(&str, &str); 2] = [
    (
        "rust/gate/crates/land_run/src/cheap.rs",
        "rust/gate/crates/land_run/src/cheap.rs",
    ),
    (
        "rust/gate/crates/land_base/src/unfinished.rs",
        "rust/gate/crates/land_base/src/unfinished.rs",
    ),
];

// `path` at the base, or at its path before the move ([`MOVED`]) where the base does not hold it.
fn base_text(root: &Path, base: &str, path: &str) -> String {
    let text = file_at(root, Some(base), path);
    match MOVED.iter().find(|(now, _)| *now == path) {
        Some((_, was)) if text.is_empty() => file_at(root, Some(base), was),
        _ => text,
    }
}

// The refusal items `head` adds: the numbers past the base's count up to the head's.
pub(super) fn refusal_items(file: &str, before: &str, after: &str) -> Vec<Item> {
    let call = REFUSALS.1;
    (before.matches(call).count() + 1..=after.matches(call).count())
        .map(|k| Item {
            kind: "landing refusal",
            name: format!("landing refusal {file} #{k}"),
            file: String::new(),
        })
        .collect()
}

// PROCESS: MECHANISM_ARRIVES_WITH_AUDIT.landing_step
// The make targets whose recipes are a landing: a script they call is a landing step.
const LANDING_TARGETS: [&str; 3] = ["land", "land-batch", "land-tooling"];

// The push's own scripts, read whole: what `make land-tooling`'s recipe runs, and the push every landing ends with.
const LANDING_SCRIPTS: [&str; 2] = ["scripts/land-tooling.sh", "scripts/sync-with-main.sh"];

// The recipe lines of `LANDING_TARGETS` in a Makefile, with the value of each Makefile variable they expand (`$(LAND_RUN)`), and of
// each those expand in turn, after them.
pub(super) fn landing_recipes(makefile: &str) -> String {
    let (mut text, mut vars) = (String::new(), Vec::new());
    let (mut landing, mut held): (bool, Option<&str>) = (false, None);
    for line in makefile.lines() {
        if let Some(name) = held {
            // a variable's value carried over a `\`-ended line
            vars.push((name, line));
            held = line.ends_with('\\').then_some(name);
        } else if let Some(recipe) = line.strip_prefix('\t') {
            if landing {
                text.push_str(recipe);
                text.push('\n');
            }
        } else if !line.trim().is_empty() {
            // as `make_graph` reads it: a blank line keeps the rule, any other line that is no rule's ends it
            landing = rule(line)
                .is_some_and(|(names, _)| names.iter().any(|n| LANDING_TARGETS.contains(n)));
            if let Some((name, value)) = line.split_once('=') {
                let name = name.trim_end_matches([' ', ':', '?', '+']);
                vars.push((name, value));
                held = line.ends_with('\\').then_some(name);
            }
        }
    }
    let (mut seen, mut from) = (BTreeSet::new(), 0);
    while let Some(at) = text[from..].find("$(") {
        from += at + 2;
        let name: String = text[from..]
            .chars()
            .take_while(|c| c.is_ascii_alphanumeric() || *c == '_')
            .collect();
        if text[from + name.len()..].starts_with(')') && seen.insert(name.clone()) {
            for (_, value) in vars.iter().filter(|(n, _)| *n == name) {
                text.push_str(value);
                text.push('\n');
            }
        }
    }
    text
}

mod scripts;
#[cfg(test)]
mod tests;

use scripts::landing_scripts;

// PROCESS: MECHANISM_ARRIVES_WITH_AUDIT.delta_alone
// Everything `head` adds against `base` that owes an entry, in order.
pub(super) fn items(root: &Path, base: &str, head: &Head<'_>) -> Vec<Item> {
    let rev = match head {
        Head::Tree => None,
        Head::Rev(r) => Some(*r),
    };
    let mut out: Vec<Item> = added_paths(root, base, head)
        .into_iter()
        .map(|p| Item {
            kind: if is_agent(&p) {
                "agent file"
            } else {
                "guard module"
            },
            file: p.clone(),
            name: p,
        })
        .collect();
    let before = scope_consts(root, Some(base));
    out.extend(
        scope_consts(root, rev)
            .into_iter()
            .filter(|(n, _)| !before.contains_key(n))
            .map(|(name, file)| Item {
                kind: "numeric constant",
                name,
                file,
            }),
    );
    let before = chain_reach(&makefile_at(root, Some(base)));
    out.extend(
        chain_reach(&makefile_at(root, rev))
            .difference(&before)
            .map(|n| Item {
                kind: "make target in the gate chain",
                name: format!("make {n}"),
                file: "Makefile".to_owned(),
            }),
    );
    for (path, opener, kind) in STEPS {
        let before = step_names(&base_text(root, base, path), opener);
        out.extend(
            step_names(&file_at(root, rev, path), opener)
                .difference(&before)
                .map(|n| Item {
                    kind,
                    name: format!("{kind} {n}"),
                    file: (*path).to_owned(),
                }),
        );
    }
    let before = landing_phases(root, Some(base));
    out.extend(
        landing_phases(root, rev)
            .into_iter()
            .filter(|(n, _)| !before.contains_key(n))
            .map(|(name, file)| Item {
                kind: "landing phase",
                name: format!("landing phase {name}"),
                file,
            }),
    );
    for (path, file) in REFUSALS.0 {
        out.extend(
            refusal_items(
                file,
                &base_text(root, base, path),
                &file_at(root, rev, path),
            )
            .into_iter()
            .map(|i| Item {
                file: (*path).to_owned(),
                ..i
            }),
        );
    }
    let before = landing_scripts(root, Some(base));
    out.extend(
        landing_scripts(root, rev)
            .difference(&before)
            .map(|n| Item {
                kind: "landing script",
                name: format!("landing script {n}"),
                file: String::new(),
            }),
    );
    out.sort();
    out
}
