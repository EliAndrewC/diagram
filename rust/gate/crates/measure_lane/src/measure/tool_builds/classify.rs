// Rows D and E: each candidate build classed by the crates its task's commits change and whether its tree's HEAD then stood on develop.
// In the order asked: it compiled nothing (under 1 s); its HEAD is off develop; its task has no commit, or the line names no task; a
// tool source of its own crates is edited (row E's `RUST_OWN`; row D's own by its make, `paper_own`, and the dispatch;
// the workspace's files for both); some other tool source is edited, taken to be a crate it builds on, the class `leftover.rs`
// explains; no tool source at all. Tests and `.md` files of the gate's crates (`rust/gate/crates/`) are not sources; elsewhere under
// `rust/` they count as sources. The task's whole diff is read, so it is an upper bound on what one build carried.

use std::collections::{BTreeMap, BTreeSet};
use std::fmt::Write as _;

use super::count::{is_d, is_e, Build};

// The classes, in the order they are asked.
pub const NOTHING: &str = "nothing to compile (<1 s)";
pub const OFF: &str = "tree off develop (HEAD not an ancestor)";
pub const NO_COMMIT: &str = "task has no commit: edit unknown";
pub const OWN: &str = "own crate edited";
pub const LEFT: &str = "only a crate it builds on edited";
pub const NO_SOURCE: &str = "no tool source in the task commits";

// `karo-rust`'s own crates: the `SOURCES` of its arm in `scripts/gates/karo-gate.sh` (a test holds the two alike).
pub const RUST_OWN: [&str; 6] = ["comments", "core", "memory", "rustc", "rustc_base", "tree"];

// What the classing asks of git and the trees' reflogs.
pub trait History {
    // The tree's HEAD at `t` (epoch seconds), from its reflog.
    fn head_at(&self, tree: &str, t: f64) -> Option<String>;
    // Is `sha` a commit of develop?
    fn on_develop(&self, sha: &str) -> bool;
    // The count of the task's commits (subject `<feature> <task>`) and the files their first-parent diffs change.
    fn task_files(&self, feature: &str, task: &str) -> (usize, BTreeSet<String>);
}

// A candidate classed: its build, its row (`D` or `E`), its class, its tree's HEAD then, whether that is develop's, and its task's
// crates (`<crate>:test/doc` for a test or document of it).
#[derive(Clone, Debug)]
pub struct Row {
    pub build: Build,
    pub kind: char,
    pub why: &'static str,
    pub head: Option<String>,
    pub on_develop: Option<bool>,
    pub crates: BTreeSet<String>,
}

// The gate crates a paperwork make lives in: `tools_paperwork`'s in `scripts/hooks/lib/tool-command.sh` (a test holds the two alike).
#[must_use]
pub fn paper_own(make: &str) -> &'static [&'static str] {
    match make {
        "decide" | "plan-delta" | "plan-verdict" => &["checks", "plan"],
        "process-refs" => &["checks", "process_checks"],
        "task-time" => &["measure", "measure_time", "measure_where"],
        "task-withdraw" => &["task"],
        "claims-triage" => &["claims"],
        _ => &[],
    }
}

// The crates a candidate's command lives in.
#[must_use]
pub fn own(b: &Build) -> &'static [&'static str] {
    if is_e(b) {
        &RUST_OWN
    } else {
        paper_own(&b.make)
    }
}

// A changed file's label: its gate crate (`:test/doc` for a test or a `.md`), `guard:<crate>`, `gate-dispatch`, `workspace`, or
// `other:<dir>` of `rust/`; none outside `rust/` and the cargo config.
#[must_use]
pub fn crate_of(path: &str) -> Option<String> {
    if let Some(rest) = path.strip_prefix("rust/gate/crates/") {
        let (c, inner) = rest.split_once('/').unwrap_or((rest, ""));
        let test_or_doc = inner
            .split('/')
            .any(|p| p == "tests" || p == "test" || p == "tests.rs" || p == "test.rs")
            || inner.ends_with("_tests.rs")
            || inner.ends_with("_test.rs")
            || inner.ends_with(".md");
        return Some(if test_or_doc {
            format!("{c}:test/doc")
        } else {
            c.to_owned()
        });
    }
    if let Some(rest) = path.strip_prefix("rust/guard/") {
        // a crate stands in `rust/guard/` itself or in its `shared/`
        let of = rest.strip_prefix("shared/").unwrap_or(rest);
        return Some(format!(
            "guard:{}",
            of.split('/').next().unwrap_or_default()
        ));
    }
    if path.starts_with("rust/gate/src/") || path == "rust/gate/Cargo.toml" {
        return Some("gate-dispatch".to_owned());
    }
    if matches!(
        path,
        "rust/Cargo.toml" | "rust/Cargo.lock" | ".cargo/config.toml"
    ) {
        return Some("workspace".to_owned());
    }
    path.strip_prefix("rust/")
        .map(|rest| format!("other:{}", rest.split('/').next().unwrap_or_default()))
}

// A candidate's class.
fn why(
    b: &Build,
    kind: char,
    on_develop: Option<bool>,
    commits: usize,
    crates: &BTreeSet<String>,
) -> &'static str {
    let own = own(b);
    let owns =
        |c: &str| own.contains(&c) || c == "workspace" || (kind == 'D' && c == "gate-dispatch");
    let src: Vec<&String> = crates
        .iter()
        .filter(|c| !c.ends_with(":test/doc"))
        .collect();
    if b.secs() < 1.0 {
        NOTHING
    } else if on_develop == Some(false) {
        OFF
    } else if commits == 0 {
        NO_COMMIT
    } else if src.iter().any(|c| owns(c)) {
        OWN
    } else if !src.is_empty() {
        LEFT
    } else {
        NO_SOURCE
    }
}

// Each D and E candidate of the builds, classed.
#[must_use]
pub fn classify(builds: &[Build], h: &dyn History) -> Vec<Row> {
    let mut out = Vec::new();
    for b in builds {
        let kind = if is_e(b) {
            'E'
        } else if is_d(b) {
            'D'
        } else {
            continue;
        };
        let head = h.head_at(&b.tree, b.a);
        let on_develop = head.as_deref().map(|s| h.on_develop(s));
        let (commits, files) = if b.task.is_empty() {
            (0, BTreeSet::new())
        } else {
            h.task_files(&b.feature, &b.task)
        };
        let crates: BTreeSet<String> = files.iter().filter_map(|f| crate_of(f)).collect();
        let why = why(b, kind, on_develop, commits, &crates);
        out.push(Row {
            build: b.clone(),
            kind,
            why,
            head,
            on_develop,
            crates,
        });
    }
    out
}

// The rows by row and class: builds, seconds building and waiting.
#[must_use]
pub fn table(rows: &[Row]) -> String {
    let mut tab: BTreeMap<(char, &str), (usize, f64, f64)> = BTreeMap::new();
    for r in rows {
        let t = tab.entry((r.kind, r.why)).or_default();
        t.0 += 1;
        t.1 += r.build.secs();
        t.2 += r.build.wait;
    }
    let mut out = String::new();
    for ((k, why), (n, s, w)) in tab {
        let _ = writeln!(
            out,
            "{k}  {why:<45} {n:>4} builds {s:>7.0} s {w:>7.0} s wait"
        );
    }
    out
}
