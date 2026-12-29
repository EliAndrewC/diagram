// ONE FEATURE SET AN OUTSIDE LIBRARY ACROSS A FAMILY'S TEST BUILDS. `feature_sets.rs` holds a workspace crate to one set, but an outside
// crate's features come from the outside crates' own manifests too, which it does not read. One root that names `aho-corasick` with
// `default`, where the others reach it through `regex-automata` with its features by name, is enough to have every library above it
// compiled twice, and nothing else says so.
//
// PROCESS: RUST_BUILD_SETTINGS.one_feature_set
// THE RULE: over the test build of each crate of the gate (`rust/gate` and all under it, its programs too), an outside library is
// compiled with the same features whichever crate is the root; and so over the guard's (`rust/guard` and all under it). Each is a family
// by itself, for a run joins its builds a family at a time (`rustc`'s `family`). `embed` and `building_maps` build sets of their own and are not judged.
//
// WHY THE GUARD: `karo_base` names `memchr`, which turns its `default` on for every crate that builds on the base. A crate split out below
// the base gets `memchr` through `regex` alone, without it, and its own test build compiled `serde_json`, `fancy-regex` and the crates
// above them a second time, with nothing to say so.
//
// It reads `cargo metadata` (offline, nothing compiled): each package's features and dependencies, and the lock's graph resolved for
// the host. Cargo's feature resolver (version 2) is followed for each root: a dev-dependency for the root alone, an optional
// dependency only once a feature turns it on (`dep:x`, `x/f`; `x?/f` only while `x` is on), and a build-dependency or a proc macro,
// with everything under it, built for the host with features of its own.

use std::collections::{BTreeMap, BTreeSet};
use std::path::{Path, PathBuf};
use std::process::Command;

use serde_json::Value;

#[derive(Clone, Copy, PartialEq, Eq)]
enum Kind {
    Normal,
    Dev,
    Build,
}

// One dependency of a package, as its manifest names it, resolved to the package the lock gives.
struct Dep {
    to: usize,
    // the name a feature of the package calls it by: its `rename`, or the package's name
    key: String,
    kind: Kind,
    optional: bool,
    default: bool,
    features: Vec<String>,
}

// What the metadata says of a package.
struct Pkg {
    // its name and version, as a message names it
    label: String,
    // the directory of a workspace crate, relative to the repository; empty for an outside crate
    dir: String,
    proc_macro: bool,
    features: BTreeMap<String, Vec<String>>,
    deps: Vec<Dep>,
}

// A package compiled for the target (false) or for the host (true).
type Unit = (usize, bool);

fn strings(value: &Value) -> Vec<String> {
    let list = value.as_array().map(Vec::as_slice).unwrap_or_default();
    list.iter()
        .filter_map(Value::as_str)
        .map(str::to_owned)
        .collect()
}

fn kind(value: &Value) -> Kind {
    match value.as_str() {
        Some("dev") => Kind::Dev,
        Some("build") => Kind::Build,
        _ => Kind::Normal,
    }
}

// The package `value` of the metadata, its dependencies left for `linked`; `top` is the repository's directory.
fn package(value: &Value, top: &str) -> Pkg {
    let dir = match value["source"] {
        Value::Null => {
            let manifest = value["manifest_path"].as_str().unwrap_or_default();
            let dir = manifest.strip_suffix("/Cargo.toml").unwrap_or(manifest);
            dir.strip_prefix(top)
                .unwrap_or(dir)
                .trim_start_matches('/')
                .to_owned()
        }
        _ => String::new(),
    };
    let targets = value["targets"]
        .as_array()
        .map(Vec::as_slice)
        .unwrap_or_default();
    let features = value["features"].as_object().into_iter().flatten();
    Pkg {
        label: format!(
            "{} {}",
            value["name"].as_str().unwrap_or_default(),
            value["version"].as_str().unwrap_or_default()
        ),
        dir,
        proc_macro: targets
            .iter()
            .any(|t| strings(&t["kind"]).iter().any(|k| k == "proc-macro")),
        features: features.map(|(k, v)| (k.clone(), strings(v))).collect(),
        deps: Vec::new(),
    }
}

// The dependencies of `pkg`, the package at `node` of the lock's graph: each manifest entry the graph keeps for the platform.
fn linked(pkg: &Value, node: &Value, index: &BTreeMap<&str, usize>, names: &[&str]) -> Vec<Dep> {
    let entries = pkg["dependencies"]
        .as_array()
        .map(Vec::as_slice)
        .unwrap_or_default();
    let mut out = Vec::new();
    for edge in node["deps"].as_array().into_iter().flatten() {
        let Some(&to) = edge["pkg"].as_str().and_then(|id| index.get(id)) else {
            continue;
        };
        for how in edge["dep_kinds"].as_array().into_iter().flatten() {
            let named = entries.iter().filter(|e| {
                e["name"].as_str() == Some(names[to])
                    && kind(&e["kind"]) == kind(&how["kind"])
                    && e["target"] == how["target"]
            });
            out.extend(named.map(|e| {
                Dep {
                    to,
                    key: e["rename"]
                        .as_str()
                        .or(e["name"].as_str())
                        .unwrap_or_default()
                        .to_owned(),
                    kind: kind(&e["kind"]),
                    optional: e["optional"].as_bool() == Some(true),
                    default: e["uses_default_features"].as_bool() != Some(false),
                    features: strings(&e["features"]),
                }
            }));
        }
    }
    out
}

// Every package of the metadata `meta` with its dependencies; `top` is the repository's directory.
fn graph(meta: &Value, top: &str) -> Vec<Pkg> {
    let values = meta["packages"]
        .as_array()
        .map(Vec::as_slice)
        .unwrap_or_default();
    let index: BTreeMap<&str, usize> = values
        .iter()
        .enumerate()
        .filter_map(|(i, p)| Some((p["id"].as_str()?, i)))
        .collect();
    let names: Vec<&str> = values
        .iter()
        .map(|p| p["name"].as_str().unwrap_or_default())
        .collect();
    let mut pkgs: Vec<Pkg> = values.iter().map(|p| package(p, top)).collect();
    for node in meta["resolve"]["nodes"].as_array().into_iter().flatten() {
        if let Some(&at) = node["id"].as_str().and_then(|id| index.get(id)) {
            pkgs[at].deps = linked(&values[at], node, &index, &names);
        }
    }
    pkgs
}

// What one root's test build turns on: each unit's features, and each optional dependency turned on.
#[derive(Default)]
struct Build {
    on: BTreeMap<Unit, BTreeSet<String>>,
    deps_on: BTreeSet<(Unit, String)>,
}

impl Build {
    fn size(&self) -> usize {
        self.on.values().map(|f| f.len() + 1).sum::<usize>() + self.deps_on.len()
    }

    // The dependencies of `unit` the build compiles: a dev-dependency for the root alone, an optional one once turned on.
    fn edges<'a>(&self, pkgs: &'a [Pkg], unit: Unit, root: usize) -> Vec<&'a Dep> {
        let deps = pkgs[unit.0]
            .deps
            .iter()
            .filter(|d| d.kind != Kind::Dev || unit == (root, false));
        deps.filter(|d| !d.optional || self.deps_on.contains(&(unit, d.key.clone())))
            .collect()
    }
}

// The unit `dep` of `unit` is compiled as: for the host under a host unit, a build-dependency or a proc macro.
fn child(pkgs: &[Pkg], unit: Unit, dep: &Dep) -> Unit {
    (
        dep.to,
        unit.1 || dep.kind == Kind::Build || pkgs[dep.to].proc_macro,
    )
}

// One value of a feature of `unit`'s turned on: `dep:x`, `x/f`, `x?/f` or another feature.
fn turn(pkgs: &[Pkg], root: usize, unit: Unit, value: &str, build: &mut Build) {
    if let Some(key) = value.strip_prefix("dep:") {
        build.deps_on.insert((unit, key.to_owned()));
        return;
    }
    let Some((key, feature)) = value.split_once('/') else {
        build.on.entry(unit).or_default().insert(value.to_owned());
        return;
    };
    let (key, weak) = key.strip_suffix('?').map_or((key, false), |k| (k, true));
    let optional = pkgs[unit.0].deps.iter().any(|d| d.key == key && d.optional);
    if !weak && optional {
        build.deps_on.insert((unit, key.to_owned()));
        // an optional dependency's own feature, where the package has one
        if pkgs[unit.0].features.contains_key(key) {
            build.on.entry(unit).or_default().insert(key.to_owned());
        }
    }
    for dep in build
        .edges(pkgs, unit, root)
        .into_iter()
        .filter(|d| d.key == key)
    {
        build
            .on
            .entry(child(pkgs, unit, dep))
            .or_default()
            .insert(feature.to_owned());
    }
}

// The features each unit is compiled with in the test build of the package `root`.
fn resolved(pkgs: &[Pkg], root: usize) -> BTreeMap<Unit, BTreeSet<String>> {
    let mut build = Build::default();
    build.on.insert((root, false), BTreeSet::new());
    loop {
        let before = build.size();
        for unit in build.on.keys().copied().collect::<Vec<_>>() {
            for feature in build.on[&unit].clone() {
                for value in pkgs[unit.0].features.get(&feature).into_iter().flatten() {
                    turn(pkgs, root, unit, value, &mut build);
                }
            }
            for dep in build.edges(pkgs, unit, root) {
                let set = build.on.entry(child(pkgs, unit, dep)).or_default();
                set.extend(dep.features.iter().cloned());
                // `default` where the package declares it, as cargo names it
                if dep.default && pkgs[dep.to].features.contains_key("default") {
                    set.insert("default".to_owned());
                }
            }
        }
        if build.size() == before {
            return build.on;
        }
    }
}

// Crates whose test builds a run joins: the name a message gives them, the directory they stand in, and how many the metadata holds at
// the least.
struct Family {
    name: &'static str,
    dir: &'static str,
    least: usize,
}

impl Family {
    fn holds(&self, pkg: &Pkg) -> bool {
        Path::new(&pkg.dir).starts_with(self.dir)
    }
}

// The families judged, each by itself.
// PROCESS: RUST_BUILD_SETTINGS.one_feature_set
const FAMILIES: [Family; 2] = [
    Family {
        name: "gate",
        dir: "rust/gate",
        least: 31,
    },
    Family {
        name: "guard",
        dir: "rust/guard",
        least: 16,
    },
];

// Each outside library the test builds of `family` compile with more than one feature set, with the sets, their roots and the mend.
fn problems(pkgs: &[Pkg], family: &Family) -> Vec<String> {
    let mut sets: BTreeMap<Unit, BTreeMap<BTreeSet<String>, Vec<&str>>> = BTreeMap::new();
    for (root, pkg) in pkgs.iter().enumerate().filter(|(_, p)| family.holds(p)) {
        for (unit, features) in resolved(pkgs, root)
            .into_iter()
            .filter(|(u, _)| pkgs[u.0].dir.is_empty())
        {
            let roots = sets.entry(unit).or_default().entry(features).or_default();
            roots.push(pkg.dir.strip_prefix("rust/").unwrap_or(&pkg.dir));
        }
    }
    let mut out = Vec::new();
    for ((at, host), by) in sets.into_iter().filter(|(_, by)| by.len() > 1) {
        let told: Vec<String> = by
            .iter()
            .map(|(features, roots)| {
                let shown = roots
                    .iter()
                    .take(3)
                    .map(|r| format!("`{r}`"))
                    .collect::<Vec<_>>()
                    .join(", ");
                let more = if roots.len() > 3 { ", ..." } else { "" };
                let named = features
                    .iter()
                    .map(String::as_str)
                    .collect::<Vec<_>>()
                    .join(", ");
                format!("[{named}] for {} ({shown}{more})", roots.len())
            })
            .collect();
        let name = pkgs[at].label.split(' ').next().unwrap_or_default();
        let host = if host {
            " built for the host (a build script's or a proc macro's)"
        } else {
            ""
        };
        out.push(format!(
            "{}{host}: the {}'s test builds compile it with {} feature sets - {} - so it and every library above it is built once a \
             set; make them one: where the sets differ by `default` alone, name its features in its place (`default-features = \
             false`, as aho-corasick's line in rust/Cargo.toml's [workspace.dependencies] does), else add `{name} = {{ workspace = \
             true }}`, the widest set named there, to the [dev-dependencies] of each root that gets fewer (one feature set an outside \
             library across a family's test builds, feature 497 T06)",
            pkgs[at].label,
            family.name,
            by.len(),
            told.join("; ")
        ));
    }
    out
}

// What `cargo metadata` says of the workspace at `root`, resolved for this host; nothing is compiled or fetched.
fn metadata(root: &Path) -> Result<Value, String> {
    let home = PathBuf::from(std::env::var_os("HOME").unwrap_or_default());
    let host = format!("{}-unknown-linux-gnu", std::env::consts::ARCH);
    let mut cargo = Command::new(home.join(".cargo/bin/cargo"));
    cargo
        .args(["metadata", "--offline", "--locked", "--format-version", "1"])
        .args(["--filter-platform", &host, "--manifest-path"])
        .arg(root.join("rust/Cargo.toml"));
    let out = karo_os::spawn::output(&mut cargo).map_err(|e| e.to_string())?;
    if !out.status.success() {
        return Err(String::from_utf8_lossy(&out.stderr).trim_end().to_owned());
    }
    serde_json::from_slice(&out.stdout).map_err(|e| e.to_string())
}

// The rule over the workspace the metadata tells, at `top`, and that the graph read is this repository's: each family's crates are there, and the
// resolver reaches the outside ones (`checks` itself builds `serde_json` with the workspace's features).
fn judged(meta: &Value, top: &str) -> Vec<String> {
    let pkgs = graph(meta, top);
    let mut bad = Vec::new();
    for family in &FAMILIES {
        bad.extend(problems(&pkgs, family));
        let (name, held) = (family.name, pkgs.iter().filter(|p| family.holds(p)).count());
        // PROCESS: CHECK_PROVEN_TO_FIRE.subjects_counted
        if held < family.least {
            bad.push(format!("only {held} crates of the {name} are in cargo's metadata - the repository's root resolved wrong"));
        }
    }
    let checks = pkgs.iter().position(|p| p.dir == "rust/gate/crates/checks");
    let json = pkgs.iter().position(|p| p.label.starts_with("serde_json "));
    let reached = checks.zip(json).is_some_and(|(c, j)| {
        resolved(&pkgs, c)
            .get(&(j, false))
            .is_some_and(|on| on.contains("float_roundtrip"))
    });
    if !reached {
        bad.push("the resolver (rust/gate/crates/checks/src/checks/guard_deps/outside_sets.rs) does not reach serde_json from the checks crate with the workspace's `float_roundtrip` - it no longer follows cargo's metadata, so it would miss a split: mend it".to_owned());
    }
    bad
}

// The scan of the workspace at `root`.
pub(in crate::checks) fn scan(root: &Path) -> Vec<String> {
    let top = root.canonicalize().unwrap_or_else(|_| root.to_path_buf());
    metadata(&top).map_or_else(
        |e| vec![format!("cargo metadata does not read the workspace: {e}")],
        |meta| judged(&meta, &top.display().to_string()),
    )
}

#[cfg(test)]
mod tests;
