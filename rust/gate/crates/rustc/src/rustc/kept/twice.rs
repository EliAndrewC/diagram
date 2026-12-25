// A LIBRARY BUILT TWICE, SAID AS IT HAPPENS. After a family's joined build (`joined.rs`) a crate's own build has nothing to compile but,
// at the most, its own test program. Where it compiles more, cargo gave a library other features in the one build than in the other, and
// that library and every crate above it are built once for each. The build's own JSON names both, so the run says at once which library
// it was and which features differ.
//
// WHY: on 2026-12-25 one crate of the gate named a shared library with a feature no other crate asked for. Each crate's own build
// compiled the shared crates again, 28 minutes of one batch, and no line of the run said so. The scan of the manifests
// (`checks`' `guard_deps/feature_sets.rs`) refuses the forms it can read; this sees any other by what cargo did.
//
// A joined `make lint-fix` (`lint/joined.rs`) says nothing here: it asks no build of its own after.

use std::collections::{BTreeMap, BTreeSet};
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex, PoisonError};

use serde_json::Value;

use super::super::{shown, World};

// Each package a build named, by cargo's id of it, with each set of features it was built with.
type Sets = BTreeMap<String, BTreeSet<BTreeSet<String>>>;

// What the run's joined builds named, by the command and the crate that one of them built.
#[derive(Default)]
pub(in crate::rustc) struct Together(Mutex<BTreeMap<(String, PathBuf), Arc<Sets>>>);

// The packages a build's JSON names, those of `keep` alone.
fn sets(stdout: &str, keep: impl Fn(&Value) -> bool) -> Sets {
    let mut out = Sets::new();
    let artifacts = stdout
        .lines()
        .filter(|l| l.starts_with('{'))
        .filter_map(|l| serde_json::from_str::<Value>(l).ok())
        .filter(|v| v["reason"] == "compiler-artifact" && keep(v));
    for v in artifacts {
        let features = v["features"].as_array().into_iter().flatten();
        let features = features.filter_map(|f| f.as_str().map(str::to_owned));
        out.entry(v["package_id"].as_str().unwrap_or_default().to_owned())
            .or_default()
            .insert(features.collect());
    }
    out
}

// A package's name in cargo's id of it: `<source>#<name>@<version>`, or `<source>/<name>#<version>` where its directory bears it.
fn name_of(id: &str) -> &str {
    let (source, end) = id.split_once('#').unwrap_or((id, ""));
    end.split_once('@').map_or_else(
        || source.rsplit('/').next().unwrap_or(source),
        |(name, _)| name,
    )
}

// How a set of features differs from the one nearest it of the joined build's `sets`; none where it is one of them.
fn differs(own: &BTreeSet<String>, sets: &BTreeSet<BTreeSet<String>>) -> Option<String> {
    let near = sets
        .iter()
        .min_by_key(|s| s.symmetric_difference(own).count())?;
    let words = |a: &BTreeSet<String>, b: &BTreeSet<String>, only: &str| {
        let more: Vec<String> = a.difference(b).map(|f| format!("`{f}`")).collect();
        (!more.is_empty()).then(|| format!("{} {only}", more.join(", ")))
    };
    let both = [
        words(near, own, "in the joined build alone"),
        words(own, near, "in its own alone"),
    ];
    let said: Vec<String> = both.into_iter().flatten().collect();
    (!said.is_empty()).then(|| said.join(", "))
}

impl Together {
    fn with<T>(&self, go: impl FnOnce(&mut BTreeMap<(String, PathBuf), Arc<Sets>>) -> T) -> T {
        go(&mut self.0.lock().unwrap_or_else(PoisonError::into_inner))
    }

    // A green joined build of `cmd` over `crates`, whose JSON is `stdout`.
    pub(super) fn built(&self, cmd: &str, crates: &[&Path], stdout: &str) {
        let sets = Arc::new(sets(stdout, |_| true));
        self.with(|all| {
            for one in crates {
                all.insert((cmd.to_owned(), one.to_path_buf()), sets.clone());
            }
        });
    }

    // What the crate's own green build `stdout` compiled again after a joined one that built it, as the line that says so; none where no
    // joined build did, or its own test program was all it compiled.
    fn again(&self, cmd: &str, manifest: &Path, shown: &str, stdout: &str) -> Option<String> {
        let joined =
            self.with(|all| all.get(&(cmd.to_owned(), manifest.to_path_buf())).cloned())?;
        let own = manifest.to_str();
        let more = sets(stdout, |v| {
            let program = v["profile"]["test"] == Value::Bool(true);
            v["fresh"] == Value::Bool(false) && !(program && v["manifest_path"].as_str() == own)
        });
        if more.is_empty() {
            return None;
        }
        let split: Vec<String> = more
            .iter()
            .filter_map(|(id, got)| {
                let sets = joined.get(id)?;
                let how = got.iter().find_map(|own| differs(own, sets))?;
                Some(format!("{} ({how})", name_of(id)))
            })
            .collect();
        let why = if split.is_empty() {
            let names: Vec<&str> = more.keys().map(|id| name_of(id)).collect();
            format!(
                "{}. No feature of them differs: a source or a setting moved between the two builds",
                names.join(", ")
            )
        } else {
            format!(
                "{}, and what is built on it. Give it one feature set in the manifests (RUST_BUILD_SETTINGS.one_feature_set)",
                split.join("; ")
            )
        };
        Some(format!(
            "BUILT TWICE: {shown}'s own build compiled {} package(s) again after the joined build: {why}.",
            more.len()
        ))
    }
}

// The crate's own green build of `cmd` told to the run: what it built a second time is said at once.
// PROCESS: RUST_BUILD_SETTINGS.one_feature_set
pub(in crate::rustc) fn say(world: &World, cmd: &str, manifest: &Path, stdout: &str) {
    let shown = shown(world, manifest);
    if let Some(line) = world.together.again(cmd, manifest, &shown, stdout) {
        (world.at_once)(&line);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const OWN: &str = "/w/a/Cargo.toml";

    // A build's word for one package: its name, its features (JSON), its manifest and whether it is a test program.
    fn one(id: &str, features: &str, manifest: &str, test: bool) -> String {
        format!("{{\"reason\":\"compiler-artifact\",\"package_id\":\"{id}\",\"manifest_path\":\"{manifest}\",\"features\":{features},\"profile\":{{\"test\":{test}}},\"fresh\":false}}\n")
    }

    // Catches the crate's own test program taken for a library, and one with no feature apart said to have one.
    // Asserts RUST_BUILD_SETTINGS.one_feature_set.
    #[test]
    fn its_own_test_program_is_no_second_build_and_a_moved_source_is_told_as_one() {
        let together = Together::default();
        let own = Path::new(OWN);
        let base = |features: &str| {
            one(
                "path+file:///w/base#0.1.0",
                features,
                "/w/base/Cargo.toml",
                false,
            )
        };
        let program = one("path+file:///w/a#0.1.0", "[]", OWN, true);
        let ask = |cmd: &str, out: &str| together.again(cmd, own, "a", out);
        assert_eq!(ask("test", &base("[]")), None);
        together.built(
            "test",
            &[own],
            &(base("[\"x\"]") + &base("[\"x\",\"y\",\"z\"]") + "not json\n"),
        );
        assert_eq!(ask("test", &program), None);
        // another command's build is not the joined one's second
        assert_eq!(ask("test-counters", &base("[]")), None);
        let moved = "BUILT TWICE: a's own build compiled 1 package(s) again after the joined build: base. No feature of them differs: a source or a setting moved between the two builds.";
        assert_eq!(
            ask("test", &(base("[\"x\"]") + &program)).as_deref(),
            Some(moved)
        );
        // the nearest of the joined build's sets is the one compared
        let split = ask("test", &base("[\"x\",\"y\"]")).unwrap();
        assert!(split.contains(": base (`y` in its own alone), and"));
    }

    // Catches a line that names a library by its directory or its source where cargo gives its name.
    // Asserts RUST_BUILD_SETTINGS.one_feature_set.
    #[test]
    fn a_package_s_name_is_read_from_each_form_of_its_id() {
        assert_eq!(name_of("registry+https://x/index#serde@1.0.2"), "serde");
        assert_eq!(name_of("path+file:///w/shared/lane#0.1.0"), "lane");
        assert_eq!(name_of("x"), "x");
    }
}
