// ONE FEATURE SET A LIBRARY IN EVERY TEST BUILD. The gate builds a crate's tests one manifest a call, and the coverage build with `-p`
// for the crates that owe it, and cargo unifies features over what one call selects. So a feature that a dev-dependency turns on, such as
// `testkit`, can be on in one call and off in the next, and then the library and every crate above it are compiled again under another
// hash.
//
// PROCESS: RUST_BUILD_SETTINGS.one_feature_set
// THE RULE: over the test build of every crate under `rust/` - the crate, what it names in `[dependencies]` and
// `[dev-dependencies]`, and what those name in `[dependencies]`, a feature turning on what its `[features]` line lists - a
// workspace crate gets the SAME features whichever crate is the root. A root that gets fewer is told the line to add to its
// `[dev-dependencies]`; a crate that is the root itself names itself there (`path = "."`), which cargo allows of a
// dev-dependency. A production build reads no `[dev-dependencies]`, so the lines change nothing the tools compile in.
//
// This reads the manifests as cargo's feature resolver (version 2) does for the forms the workspace writes - a path dependency
// on one line, `name = { path = "..", features = [".."] }`. What it cannot see (a feature named on the command line, as
// `counters` is) it does not judge.

use std::collections::{BTreeMap, BTreeSet};
use std::path::Path;

use l7r_gate_core::record::repo::git_show;

use super::{manifests, uncommented};
use crate::checks::documents::files_under;
use crate::checks::{git_z, Outcome};

// The name the runs of `cli` are recorded under in the `usage_log`.
pub(in crate::checks) const USAGE_LOG_TOOL: &str = "check-feature-sets";
const USAGE: &str = "usage: l7r-gate check feature-sets --delta ROOT\n";

// PROCESS: RUST_BUILD_SETTINGS.one_feature_set
// A feature that is NOT one set across the workspace, on purpose: the crate, the feature, and the directory whose crates alone are held
// to it. The shared crates' `test-env` makes `env` read a test thread's own map. The guard's tests need that, and a gate crate's tests
// read the process's environment, so only the guard's family is held to one set. No crate outside that directory may turn the feature on
// (`strays`): cargo gives it to every crate of a joined build, and each one's own build then compiles the library again without it.
const APART: [(&str, &str, &str); 10] = [
    ("l7r_text", "test-env", "rust/guard"),
    ("l7r_os", "test-env", "rust/guard"),
    ("l7r_base", "test-env", "rust/guard"),
    ("l7r_records", "test-env", "rust/guard"),
    ("l7r_tree_walk", "test-env", "rust/guard"),
    ("l7r_check_rounds", "test-env", "rust/guard"),
    ("l7r_hooks", "test-env", "rust/guard"),
    ("l7r_lane", "test-env", "rust/guard"),
    ("l7r_lane_facts", "test-env", "rust/guard"),
    ("l7r_paths", "test-env", "rust/guard"),
];

// What a manifest says of its crate.
#[derive(Clone, Default)]
struct Crate {
    name: String,
    // Each feature with what it turns on.
    features: BTreeMap<String, Vec<String>>,
    // Each path dependency: its directory, the features named, and whether it is a dev-dependency.
    deps: Vec<(String, Vec<String>, bool)>,
}

// The quoted words of `list`.
fn quoted(list: &str) -> Vec<String> {
    list.split('"')
        .skip(1)
        .step_by(2)
        .map(str::to_owned)
        .collect()
}

// `path` from the directory `dir`, its `.` and `..` resolved.
fn joined(dir: &str, path: &str) -> String {
    let mut parts: Vec<&str> = dir.split('/').collect();
    for part in path.split('/') {
        match part {
            ".." => {
                parts.pop();
            }
            "." => {}
            _ => parts.push(part),
        }
    }
    parts.join("/")
}

// The directory `to` as a manifest in the directory `from` names it.
fn relative(from: &str, to: &str) -> String {
    let (a, b): (Vec<&str>, Vec<&str>) = (from.split('/').collect(), to.split('/').collect());
    let same = a.iter().zip(&b).take_while(|(x, y)| x == y).count();
    let mut parts = vec![".."; a.len() - same];
    parts.extend(&b[same..]);
    if parts.is_empty() {
        return ".".to_owned();
    }
    parts.join("/")
}

// The crate of the manifest `text`, which stands in the directory `dir`.
fn parse(dir: &str, text: &str) -> Crate {
    let mut out = Crate::default();
    let mut section = "";
    for raw in text.lines() {
        let line = uncommented(raw).trim();
        if line.starts_with('[') {
            section = line;
        }
        let Some((key, value)) = line.split_once('=') else {
            continue;
        };
        let (key, value) = (key.trim(), value.trim());
        match section {
            "[package]" if key == "name" => out.name = quoted(value).concat(),
            "[features]" => {
                out.features.insert(key.to_owned(), quoted(value));
            }
            "[dependencies]" | "[dev-dependencies]" => {
                let path = value
                    .split_once("path = \"")
                    .and_then(|(_, rest)| rest.split_once('"'));
                let Some((path, _)) = path else {
                    continue;
                };
                let features = value
                    .split_once("features = [")
                    .and_then(|(_, rest)| rest.split_once(']'))
                    .map_or(Vec::new(), |(list, _)| quoted(list));
                let dev = section == "[dev-dependencies]";
                out.deps.push((joined(dir, path), features, dev));
            }
            _ => {}
        }
    }
    out
}

// Every crate under `root/rust`, by its directory.
fn read_all(root: &Path) -> BTreeMap<String, Crate> {
    let mut found = Vec::new();
    manifests(&root.join("rust"), &mut found);
    let mut out = BTreeMap::new();
    for manifest in &found {
        let dir = manifest.parent().unwrap().strip_prefix(root).unwrap();
        let dir = dir.display().to_string();
        let krate = parse(&dir, &std::fs::read_to_string(manifest).unwrap());
        // the workspace's own manifest is no crate
        if !krate.name.is_empty() {
            out.insert(dir, krate);
        }
    }
    out
}

// The features each crate is compiled with in the test build of the crate at `root`: a dev-dependency counts for the root alone.
fn resolved(crates: &BTreeMap<String, Crate>, root: &str) -> BTreeMap<String, BTreeSet<String>> {
    let mut on: BTreeMap<String, BTreeSet<String>> = BTreeMap::new();
    let mut walked = BTreeSet::new();
    let mut todo: Vec<(String, Option<String>)> = vec![(root.to_owned(), None)];
    while let Some((dir, feature)) = todo.pop() {
        let Some(krate) = crates.get(&dir) else {
            continue;
        };
        let Some(feature) = feature else {
            if walked.insert(dir.clone()) {
                on.entry(dir.clone()).or_default();
                for (to, features, _) in krate.deps.iter().filter(|d| !d.2 || dir == root) {
                    todo.push((to.clone(), None));
                    todo.extend(features.iter().map(|f| (to.clone(), Some(f.clone()))));
                }
            }
            continue;
        };
        if on.entry(dir.clone()).or_default().insert(feature.clone()) {
            // `dep:<name>` takes an optional dependency in and is no feature of any crate
            let turns = krate.features.get(&feature).into_iter().flatten();
            for turned in turns.filter(|t| !t.starts_with("dep:")) {
                let (to, turned) = match turned.split_once('/') {
                    // a dependency's feature, the dependency named as its package
                    Some((name, its)) => (crates.iter().find(|(_, c)| c.name == name), its),
                    None => (crates.get_key_value(&dir), turned.as_str()),
                };
                todo.extend(to.map(|(d, _)| (d.clone(), Some(turned.to_owned()))));
            }
        }
    }
    on
}

// Each root whose test build compiles a crate with fewer features than another root's does, with the line that mends it.
fn problems(crates: &BTreeMap<String, Crate>) -> Vec<String> {
    let each: Vec<_> = crates.keys().map(|r| (r, resolved(crates, r))).collect();
    let mut most: BTreeMap<&String, BTreeSet<&String>> = BTreeMap::new();
    for (dir, features) in each.iter().flat_map(|(_, got)| got) {
        most.entry(dir).or_default().extend(features);
    }
    let mut out = Vec::new();
    for (root, got) in &each {
        for (dir, features) in got {
            let name = &crates[dir].name;
            let held = |f: &&&String| {
                !features.contains(**f)
                    && !APART
                        .iter()
                        .any(|(n, a, under)| n == name && a == **f && !root.starts_with(under))
            };
            for feature in most[dir].iter().filter(held) {
                out.push(format!(
                    "{root}/Cargo.toml: its test build compiles {name} without `{feature}`, and another crate's compiles it with - add \
                     `{name} = {{ path = \"{}\", features = [\"{feature}\"] }}` to its [dev-dependencies], so the library is built \
                     once for both (one feature set a library in every test and coverage build, feature 451 T325)",
                    relative(root, dir)
                ));
            }
        }
    }
    out
}

// Each root outside a held-apart feature's own family whose test build turns it on, with the mend: one line a root.
// PROCESS: RUST_BUILD_SETTINGS.one_feature_set
fn strays(crates: &BTreeMap<String, Crate>) -> Vec<String> {
    let mut out = Vec::new();
    for root in crates.keys() {
        let got = resolved(crates, root);
        let on: Vec<String> = APART
            .iter()
            .filter(|(name, feature, under)| {
                !root.starts_with(under)
                    && got
                        .iter()
                        .any(|(dir, on)| crates[dir].name == *name && on.contains(*feature))
            })
            .map(|(name, feature, _)| format!("{name} with `{feature}`"))
            .collect();
        if !on.is_empty() {
            out.push(format!(
                "{root}/Cargo.toml: its test build compiles {}, a feature for the guard's own crates alone: a joined build gives it to every \
                 crate beside this one, and each one's own build compiles the library and all above it again - take the feature out of \
                 the line that names it, in this manifest or one it builds on, and write the test helper it gave in this crate's own tests",
                on.join(", ")
            ));
        }
    }
    out
}

// THE ONE PLACE EACH OF THE TESTS' FEATURES IS ASKED OF THE COMPILER TO BE OFF: the feature, the place, and what tells the two apart at run
// time. A builder's own program is built with them on (`program.rs`, and the guard's `env.rs`, S160), so code that is a program's only where
// one is off would leave that program judging as a test does: no delta base, no pending message, a guard with no environment.
const TOLD_APART: [(&str, &str, &str); 2] = [
    (
        "testkit",
        "rust/gate/crates/core/src/program.rs",
        "`l7r_gate_core::program::real()` or `env()`",
    ),
    (
        "test-env",
        "rust/guard/shared/text/src/env.rs",
        "`l7r_text::env::real()` or `opt()`",
    ),
];

// Each source under `root/rust` that says so elsewhere, with the mend.
fn asked_of_the_compiler(root: &Path) -> Vec<String> {
    let mut bad = Vec::new();
    for path in files_under(&root.join("rust"), ".rs") {
        let name = path
            .strip_prefix(root)
            .unwrap_or(&path)
            .display()
            .to_string();
        let text = std::fs::read_to_string(&path).unwrap_or_default();
        for (at, line) in text.lines().enumerate() {
            let line = line.trim();
            if !line.starts_with("#[cfg(not(") {
                continue;
            }
            for (feature, place, by) in TOLD_APART {
                if name != place && line.contains(&format!("feature = \"{feature}\"")) {
                    bad.push(format!(
                        "{name}:{}: code for programs alone is told from a test's at run time, by {by}: a builder's own program is built with `{feature}` on and would lack this",
                        at + 1
                    ));
                }
            }
        }
    }
    bad
}

// The scan over every manifest under `root/rust`, and over the sources beside them.
pub(in crate::checks) fn scan(root: &Path) -> Vec<String> {
    let crates = read_all(root);
    let mut bad = problems(&crates);
    bad.extend(strays(&crates));
    bad.extend(asked_of_the_compiler(root));
    bad.extend(too_few(&crates));
    bad
}

// PROCESS: CHECK_PROVEN_TO_FIRE.subjects_counted
// Too few crates to be the repository's.
fn too_few(crates: &BTreeMap<String, Crate>) -> Option<String> {
    let read = crates.len();
    (read <= 30).then(|| {
        format!("only {read} crates found under rust/ - the repository's root resolved wrong")
    })
}

// Every manifest under `root/rust` that differs from the one at `base`, one new to git and one gone among them; None where git cannot say.
fn changed(root: &Path, base: &str) -> Option<Vec<String>> {
    let diff = [
        "diff",
        "--name-only",
        "--no-renames",
        "-z",
        base,
        "--",
        "rust",
    ];
    let mut out = git_z(root, &diff)?;
    out.extend(l7r_base::untracked::under(root, &["rust"]));
    out.retain(|p| p.ends_with("/Cargo.toml"));
    Some(out)
}

// `crates` as they stood at `base`: each of `changed` read there.
fn before(
    root: &Path,
    base: &str,
    changed: &[String],
    crates: &BTreeMap<String, Crate>,
) -> BTreeMap<String, Crate> {
    let mut out = crates.clone();
    for path in changed {
        let dir = path.trim_end_matches("/Cargo.toml");
        out.remove(dir);
        let krate = git_show(root, base, path).map(|text| parse(dir, &text));
        if let Some(krate) = krate.filter(|k| !k.name.is_empty()) {
            out.insert(dir.to_owned(), krate);
        }
    }
    out
}

// `l7r-gate check feature-sets --delta ROOT`, a step of `make builder-checks` where a manifest changed: the splits this change makes,
// before anything compiles with them. The base is the hand-in's (`L7R_DELTA_BASE`), else the merge base with `develop`. A split that stood
// at the base is another change's to mend, so it is counted and refuses nothing here; `make static` refuses each.
// PROCESS: RUST_BUILD_SETTINGS.one_feature_set
pub(in crate::checks) fn cli(args: &[String]) -> Outcome {
    let root = match args {
        [flag, root] if flag == "--delta" => Path::new(root),
        _ => return Outcome::usage(USAGE),
    };
    let base = Some(l7r_gate_core::delta_base::of(root))
        .filter(|b| !b.is_empty())
        .unwrap_or_else(|| "HEAD".to_owned());
    let Some(changed) = changed(root, &base) else {
        return Outcome::refuse(format!(
            "check-feature-sets: git could not say which manifests differ from {base}\n"
        ));
    };
    if changed.is_empty() {
        return Outcome::out("check-feature-sets: no manifest under rust/ changed\n".to_owned());
    }
    let judged = |crates: &BTreeMap<String, Crate>| [problems(crates), strays(crates)].concat();
    let crates = read_all(root);
    let stood: BTreeSet<String> = judged(&before(root, &base, &changed, &crates))
        .into_iter()
        .collect();
    let (old, mut new): (Vec<String>, Vec<String>) =
        judged(&crates).into_iter().partition(|p| stood.contains(p));
    new.extend(too_few(&crates));
    if new.is_empty() {
        return Outcome::out(format!(
            "check-feature-sets: {} manifest(s) changed, no library given a second feature set ({} crates read, {} split(s) stood before)\n",
            changed.len(),
            crates.len(),
            old.len()
        ));
    }
    let lines: Vec<String> = new
        .iter()
        .map(|p| format!("check-feature-sets: {p}\n"))
        .collect();
    Outcome::refuse(lines.concat())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::checks::tests::{based, commit, put, repo};

    // A workspace of four: `low` and `mid` carry a test-only feature, `top` turns `mid`'s on, `other` does not.
    fn seeded() -> BTreeMap<String, Crate> {
        let low = "[package]\nname = \"low\" # the base\n\n[features]\nkit = []\n";
        let mid = "[package]\nname = \"mid\"\n[features]\nkit = [\"dep:low\", \"low/kit\", \"more\", \"gone/kit\"]\nmore = []\n[dependencies]\n\
               serde = { workspace = true }\nlow = { path = \"../low\" }\n[dev-dependencies]\nfar = { path = \"../far\", features = [\"kit\"] }\n";
        let top = "[package]\nname = \"top\"\n[dependencies]\nmid = { path = \"../mid\" }\nout = { path = \"../../out\" }\n\
               [dev-dependencies]\nmid = { path = \"./../mid\", features = [\"kit\"] }\n[[bin]]\npath = \"src/main.rs\"\n";
        let other =
            "[package]\nname = \"other\"\n[dependencies]\nmid = { path = \"../../x/mid\" }\n";
        let far = "[package]\nname = \"far\"\n[features]\nkit = []\n";
        [
            ("rust/x/low", low),
            ("rust/x/mid", mid),
            ("rust/x/top", top),
            ("rust/y/other", other),
            ("rust/x/far", far),
        ]
        .into_iter()
        .map(|(dir, text)| (dir.to_owned(), parse(dir, text)))
        .collect()
    }

    // Asserts RUST_BUILD_SETTINGS.one_feature_set.
    #[test]
    fn a_root_that_gets_fewer_features_is_told_its_line() {
        let mut crates = seeded();
        let top = resolved(&crates, "rust/x/top");
        let on = |dir: &str| top[dir].iter().map(String::as_str).collect::<Vec<_>>();
        // a feature turns on its own and its dependency's, a `dep:` none; a dev-dependency below the root (`far`) and a path outside are not followed
        assert_eq!(on("rust/x/mid"), ["kit", "more"]);
        assert_eq!(on("rust/x/low"), ["kit"]);
        assert_eq!(top.len(), 3);
        let got = problems(&crates);
        assert_eq!(got.len(), 8, "{got:#?}");
        let line = "rust/y/other/Cargo.toml: its test build compiles low without `kit`, and another crate's compiles it with - add `low = \
                { path = \"../../x/low\", features = [\"kit\"] }` to its [dev-dependencies], so the library is built once for both (one \
                feature set a library in every test and coverage build, feature 451 T325)";
        assert!(got.iter().any(|p| p == line), "{got:#?}");
        // the crate that is the root names itself
        assert!(got.iter().any(|p| p.starts_with("rust/x/low/Cargo.toml:")
            && p.contains("`low = { path = \".\", features = [\"kit\"] }`")));
        assert!(got.iter().any(|p| p.starts_with("rust/x/far/Cargo.toml:")));
        assert!(!got.iter().any(|p| p.starts_with("rust/x/top/Cargo.toml:")));
        for (dir, line) in [
            ("rust/x/low", "low = { path = \".\", features = [\"kit\"] }"),
            ("rust/x/far", "far = { path = \".\", features = [\"kit\"] }"),
            ("rust/x/mid", "mid = { path = \".\", features = [\"kit\"] }"),
            (
                "rust/y/other",
                "mid = { path = \"../../x/mid\", features = [\"kit\"] }",
            ),
        ] {
            let krate = parse(dir, &format!("[dev-dependencies]\n{line}\n"));
            crates.get_mut(dir).unwrap().deps.extend(krate.deps);
        }
        assert_eq!(problems(&crates), Vec::<String>::new());
    }

    // Asserts RUST_BUILD_SETTINGS.one_feature_set.
    #[test]
    fn a_feature_held_apart_is_one_set_in_its_own_family_alone() {
        let shared = "[package]\nname = \"l7r_base\"\n[features]\ntest-env = []\n";
        let guard = "[package]\nname = \"l7r_guard\"\n[dev-dependencies]\nl7r_base = { path = \"shared/base\", features = [\"test-env\"] }\n";
        let gate = "[package]\nname = \"l7r_gate\"\n[dependencies]\nl7r_base = { path = \"../guard/shared/base\" }\n";
        let crates: BTreeMap<String, Crate> = [
            ("rust/guard/shared/base", shared),
            ("rust/guard", guard),
            ("rust/gate", gate),
        ]
        .into_iter()
        .map(|(dir, text)| (dir.to_owned(), parse(dir, text)))
        .collect();
        let got = problems(&crates);
        assert_eq!(got.len(), 1, "{got:#?}");
        assert!(got[0].starts_with(
        "rust/guard/shared/base/Cargo.toml: its test build compiles l7r_base without `test-env`"
    ));
    }

    // The fault of 2026-12-25: a gate crate's dev-dependency turned a shared library's `test-env` on, and through it the base's.
    // Asserts RUST_BUILD_SETTINGS.one_feature_set.
    #[test]
    fn a_crate_outside_the_family_that_turns_its_feature_on_is_refused() {
        let base = "[package]\nname = \"l7r_base\"\n[features]\ntest-env = []\ntestkit = []\n";
        let facts = "[package]\nname = \"l7r_lane_facts\"\n[features]\ntest-env = [\"l7r_base/test-env\"]\n[dependencies]\n\
                 l7r_base = { path = \"../base\" }\n[dev-dependencies]\nl7r_lane_facts = { path = \".\", features = [\"test-env\"] }\n";
        let sampler = |section: &str, features: &str| {
            format!(
                "[package]\nname = \"sampler\"\n[dependencies]\nl7r_lane_facts = {{ path = \"../guard/shared/lane_facts\" }}\n[{section}]\n\
                 l7r_base = {{ path = \"../guard/shared/base\", features = [\"testkit\"] }}\n\
                 l7r_lane_facts = {{ path = \"../guard/shared/lane_facts\"{features} }}\n"
            )
        };
        let above =
            "[package]\nname = \"above\"\n[dependencies]\nsampler = { path = \"../sampler\" }\n";
        let told = |sampler: &str| {
            let crates: BTreeMap<String, Crate> = [
                ("rust/guard/shared/base", base),
                ("rust/guard/shared/lane_facts", facts),
                ("rust/sampler", sampler),
                ("rust/above", above),
            ]
            .into_iter()
            .map(|(dir, text)| (dir.to_owned(), parse(dir, text)))
            .collect();
            strays(&crates)
        };
        let on = ", features = [\"test-env\"]";
        let bad = told(&sampler("dev-dependencies", on));
        assert_eq!(bad.len(), 1, "{bad:#?}");
        assert!(bad[0].starts_with(
            "rust/sampler/Cargo.toml: its test build compiles l7r_base with `test-env`, l7r_lane_facts with `test-env`, a feature for"
        ));
        // turned on for the program too, it reaches each crate built on this one
        let bad = told(&sampler("dependencies", on));
        assert_eq!(bad.len(), 2, "{bad:#?}");
        // named with no feature, or with one that is no family's own, it passes
        assert_eq!(told(&sampler("dev-dependencies", "")), Vec::<String>::new());
    }

    // Asserts RUST_BUILD_SETTINGS.one_feature_set.
    #[test]
    fn code_a_program_alone_has_is_refused_but_where_the_two_are_told_apart() {
        let root = l7r_os::tempdir::TempDir::new("feature-sets-apart");
        let off = "#[cfg(not(any(test, feature = \"testkit\")))]\nfn a() {}\n";
        let env_off = "#[cfg(not(any(test, feature = \"test-env\")))]\nfn a() {}\n";
        let (program, env) = (TOLD_APART[0].1, TOLD_APART[1].1);
        for (name, text) in [
            (program, off),
            (env, env_off),
            ("rust/guard/c.rs", env_off),
            ("rust/gate/a.rs", off),
            ("rust/gate/notes.md", off),
            (
                "rust/gate/b.rs",
                "#[cfg(any(test, feature = \"testkit\"))]\nfn b() {}\n",
            ),
        ] {
            let path = root.join(name);
            std::fs::create_dir_all(path.parent().unwrap()).unwrap();
            std::fs::write(path, text).unwrap();
        }
        let bad = asked_of_the_compiler(&root);
        assert_eq!(bad.len(), 2, "{bad:#?}");
        for (at, by) in [
            ("rust/gate/a.rs:1: ", "l7r_gate_core::program::real()"),
            ("rust/guard/c.rs:1: ", "l7r_text::env::real()"),
        ] {
            assert!(bad.iter().any(|b| b.starts_with(at) && b.contains(by)));
        }
        assert!(scan(&root).contains(&bad[0]));
    }

    fn asked(dir: &Path) -> Outcome {
        cli(&["--delta".to_owned(), dir.to_string_lossy().into_owned()])
    }

    // The manifest of a crate on `low`, `features` in its dev-dependency on it.
    fn on_low(name: &str, features: &str) -> String {
        format!(
            "[package]\nname = \"{name}\"\n[dependencies]\nlow = {{ path = \"../low\" }}\n[dev-dependencies]\n\
             low = {{ path = \"../low\", features = [{features}] }}\n"
        )
    }

    // A repository of 33 crates, `a` and `b` both on `low`, whose `kit` neither turns on; committed, and the delta's base.
    fn workspace(tag: &str) -> l7r_os::tempdir::TempDir {
        let dir = repo(tag);
        put(&dir, "rust/Cargo.toml", "[workspace]\n");
        let low = "[package]\nname = \"low\"\n[features]\nkit = []\n";
        put(&dir, "rust/low/Cargo.toml", low);
        for name in ["a", "b"] {
            put(&dir, &format!("rust/{name}/Cargo.toml"), &on_low(name, ""));
        }
        for n in 0..30 {
            let text = format!("[package]\nname = \"c{n}\"\n");
            put(&dir, &format!("rust/c{n}/Cargo.toml"), &text);
        }
        commit(&dir);
        based(&dir);
        dir
    }

    // Would catch a change that splits a library passed, and one refused that touches a manifest and splits none.
    // Asserts RUST_BUILD_SETTINGS.one_feature_set.
    #[test]
    fn a_change_that_splits_a_library_is_refused_and_one_near_it_passes() {
        let dir = workspace("feature-sets-delta");
        assert_eq!(
            asked(&dir).stdout,
            "check-feature-sets: no manifest under rust/ changed\n"
        );
        put(&dir, "rust/a/Cargo.toml", &on_low("a", "\"kit\""));
        let got = asked(&dir);
        assert_eq!((got.code, got.stdout.as_str()), (1, ""));
        // `b` is told its line though the change is `a`'s, and so is `low` itself
        assert_eq!(got.stderr.lines().count(), 2, "{}", got.stderr);
        assert!(got.stderr.contains(
            "check-feature-sets: rust/b/Cargo.toml: its test build compiles low without `kit`"
        ));
        // every crate that builds it given the feature, one of them new to git: one set
        put(&dir, "rust/b/Cargo.toml", &on_low("b", "\"kit\""));
        put(&dir, "rust/new/Cargo.toml", &on_low("new", "\"kit\""));
        let low = "[package]\nname = \"low\"\n[features]\nkit = []\n[dev-dependencies]\nlow = { path = \".\", features = [\"kit\"] }\n";
        put(&dir, "rust/low/Cargo.toml", low);
        let got = asked(&dir);
        assert_eq!((got.code, got.stderr.as_str()), (0, ""));
        assert_eq!(got.stdout, "check-feature-sets: 4 manifest(s) changed, no library given a second feature set (34 crates read, 0 split(s) stood before)\n");
    }

    // The line of ed1be910c2 (2026-12-25): a gate crate naming a guard's shared library with `test-env`.
    // Asserts RUST_BUILD_SETTINGS.one_feature_set.
    #[test]
    fn a_change_that_turns_on_a_feature_held_apart_is_refused() {
        let dir = workspace("feature-sets-apart");
        let facts = "[package]\nname = \"l7r_lane_facts\"\n[features]\ntest-env = []\n";
        put(&dir, "rust/guard/shared/lane_facts/Cargo.toml", facts);
        let sampler = |features: &str| {
            format!("[package]\nname = \"sampler\"\n[dev-dependencies]\nl7r_lane_facts = {{ path = \"../guard/shared/lane_facts\"{features} }}\n")
        };
        put(&dir, "rust/sampler/Cargo.toml", &sampler(""));
        commit(&dir);
        based(&dir);
        put(
            &dir,
            "rust/sampler/Cargo.toml",
            &sampler(", features = [\"test-env\"]"),
        );
        let got = asked(&dir);
        assert_eq!(got.code, 1);
        assert!(got.stderr.contains(
            "rust/sampler/Cargo.toml: its test build compiles l7r_lane_facts with `test-env`"
        ));
    }

    // Would catch a builder refused for a split that stood before its change, a crate taken out read as one that stands, and a tree
    // that is not the repository's called clean.
    // Asserts RUST_BUILD_SETTINGS.one_feature_set.
    // Asserts CHECK_PROVEN_TO_FIRE.subjects_counted.
    #[test]
    fn a_split_that_stood_before_is_counted_and_a_tree_with_too_few_crates_is_refused() {
        let dir = workspace("feature-sets-stood");
        put(&dir, "rust/a/Cargo.toml", &on_low("a", "\"kit\""));
        commit(&dir);
        based(&dir);
        put(
            &dir,
            "rust/c0/Cargo.toml",
            "[package]\nname = \"c0\"\nversion = \"0.2.0\"\n",
        );
        std::fs::remove_dir_all(dir.join("rust/c1")).unwrap();
        let got = asked(&dir);
        assert_eq!(got.stdout, "check-feature-sets: 2 manifest(s) changed, no library given a second feature set (32 crates read, 2 split(s) stood before)\n");
        for n in 2..4 {
            std::fs::remove_dir_all(dir.join(format!("rust/c{n}"))).unwrap();
        }
        let got = asked(&dir);
        assert_eq!(got.stderr, "check-feature-sets: only 30 crates found under rust/ - the repository's root resolved wrong\n");
    }

    // Would catch a change git could not read passed as one that splits nothing.
    // Asserts RUST_BUILD_SETTINGS.one_feature_set.
    #[test]
    fn a_base_git_does_not_know_is_refused_and_a_flag_and_a_root_are_asked() {
        let dir = repo("feature-sets-no-base");
        let got = asked(&dir);
        assert_eq!(got.code, 1);
        assert_eq!(
            got.stderr,
            "check-feature-sets: git could not say which manifests differ from HEAD\n"
        );
        let words = |list: &[&str]| list.iter().map(|w| (*w).to_owned()).collect::<Vec<_>>();
        assert_eq!(cli(&words(&["--delta"])).code, 2);
        assert_eq!(cli(&words(&["--all", "."])).code, 2);
    }
}
