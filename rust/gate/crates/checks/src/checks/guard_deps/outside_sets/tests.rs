// The resolver over seeded metadata, the gate's split told and its mends passed, and the real tree held (feature 497 T06).

use serde_json::{json, Value};

use super::{graph, problems, resolved, Pkg};

// A dependency entry: its package, kind (`null`, "dev", "build"), optional, default features, features, target, and whether the
// lock's graph keeps it for the platform.
type Entry<'a> = (&'a str, Value, bool, bool, &'a [&'a str], Value, bool);

// A seeded package: its name, directory (`None` an outside crate), proc macro, features and entries.
type Package<'a> = (
    &'a str,
    Option<&'a str>,
    bool,
    &'a [(&'a str, &'a [&'a str])],
    Vec<Entry<'a>>,
);

// Seeded metadata: each package its directory (`None` an outside crate), proc macro, features and entries.
fn meta(pkgs: &[Package]) -> Value {
    let mut packages = Vec::new();
    let mut nodes = Vec::new();
    for (name, dir, proc_macro, features, entries) in pkgs {
        let features: serde_json::Map<String, Value> = features
            .iter()
            .map(|(f, on)| ((*f).to_owned(), json!(on)))
            .collect();
        let deps: Vec<Value> = entries
            .iter()
            .map(|(to, kind, optional, default, features, target, _)| {
                json!({"name": to, "kind": kind, "rename": null, "optional": optional, "uses_default_features": default,
                       "features": features, "target": target})
            })
            .collect();
        let kept = entries.iter().filter(|e| e.6);
        let edges: Vec<Value> = kept
            .map(|e| json!({"pkg": e.0, "dep_kinds": [{"kind": e.1, "target": e.5}]}))
            .collect();
        let kind = if *proc_macro { "proc-macro" } else { "lib" };
        packages.push(json!({
            "id": name, "name": name, "version": "1.0.0",
            "source": if dir.is_some() { Value::Null } else { json!("registry+x") },
            "manifest_path": format!("/top/{}/Cargo.toml", dir.unwrap_or("reg")),
            "targets": [{"kind": [kind]}], "features": features, "dependencies": deps,
        }));
        nodes.push(json!({"id": name, "deps": edges}));
    }
    packages.push(json!({"id": "lost", "name": "lost", "source": "registry+x"}));
    json!({"packages": packages, "resolve": {"nodes": nodes}})
}

fn plain<'a>(to: &'a str, features: &'a [&'a str]) -> Entry<'a> {
    (to, Value::Null, false, true, features, Value::Null, true)
}

// `aho` as 489 T47 found it: `gate` names it with `default`, `lane` reaches it through `rx`'s optional dependency by name.
fn aho(gate_aho: Entry) -> Vec<Pkg> {
    let rx_aho = ("aho", Value::Null, true, false, &[][..], Value::Null, true);
    let m = meta(&[
        (
            "aho",
            None,
            false,
            &[("default", &["std", "perf"]), ("std", &[]), ("perf", &[])],
            vec![],
        ),
        (
            "rx",
            None,
            false,
            &[
                ("default", &["lit"]),
                ("lit", &["dep:aho", "aho/perf", "aho?/std"]),
            ],
            vec![rx_aho],
        ),
        (
            "gate",
            Some("rust/gate"),
            false,
            &[],
            vec![gate_aho, plain("rx", &[])],
        ),
        (
            "lane",
            Some("rust/gate/crates/lane"),
            false,
            &[],
            vec![plain("rx", &[])],
        ),
        // a root outside the gate's family is not judged
        (
            "mode_a",
            Some("rust/mode_a"),
            false,
            &[],
            vec![("aho", Value::Null, false, false, &[][..], Value::Null, true)],
        ),
    ]);
    graph(&m, "/top")
}

#[test]
fn an_outside_library_with_two_sets_across_the_gate_is_told_and_one_set_passes() {
    let pkgs = aho(plain("aho", &[]));
    let lane = resolved(&pkgs, 3);
    let on = |u: (usize, bool)| lane[&u].iter().map(String::as_str).collect::<Vec<_>>();
    assert_eq!(on((0, false)), ["perf", "std"]);
    assert_eq!(on((1, false)), ["default", "lit"]);
    let got = problems(&pkgs);
    assert_eq!(got.len(), 1, "{got:#?}");
    assert!(got[0].starts_with(
        "aho 1.0.0: the gate's test builds compile it with 2 feature sets - [default, perf, std] for 1 (`gate`); [perf, std] for 1 \
         (`gate/crates/lane`) - so it and every library above it is built once a set; make them one: where the sets differ by \
         `default` alone, name its features in its place"
    ), "{}", got[0]);
    assert!(got[0].ends_with("feature 497 T06)"));
    let named = (
        "aho",
        Value::Null,
        false,
        false,
        &["std", "perf"][..],
        Value::Null,
        true,
    );
    assert_eq!(problems(&aho(named)), Vec::<String>::new());
}

#[test]
fn a_dev_dependency_a_weak_feature_a_host_build_and_the_platform_are_followed_as_cargo_does() {
    let dev = (
        "x",
        json!("dev"),
        false,
        true,
        &["f"][..],
        Value::Null,
        true,
    );
    let build = (
        "x",
        json!("build"),
        false,
        false,
        &["h"][..],
        Value::Null,
        true,
    );
    let unix = (
        "x",
        Value::Null,
        false,
        false,
        &["u"][..],
        json!("cfg(unix)"),
        true,
    );
    let windows = (
        "x",
        Value::Null,
        false,
        false,
        &["w"][..],
        json!("cfg(windows)"),
        false,
    );
    let m = meta(&[
        (
            "x",
            None,
            false,
            &[
                ("default", &[]),
                ("f", &[]),
                ("h", &[]),
                ("u", &[]),
                ("w", &[]),
            ],
            vec![("y", json!("dev"), false, true, &[][..], Value::Null, true)],
        ),
        ("y", None, false, &[("default", &[])], vec![]),
        ("mac", None, true, &[], vec![plain("x", &["f"])]),
        (
            "weak",
            None,
            false,
            &[("g", &["z?/q"])],
            vec![("z", Value::Null, true, true, &[], Value::Null, true)],
        ),
        ("z", None, false, &[("q", &[])], vec![]),
        (
            "a",
            Some("rust/gate/crates/a"),
            false,
            &[],
            vec![dev, plain("weak", &["g"])],
        ),
        (
            "b",
            Some("rust/gate/crates/b"),
            false,
            &[],
            vec![plain("a", &[]), build, unix, windows, plain("mac", &[])],
        ),
    ]);
    let pkgs = graph(&m, "/top");
    let a = resolved(&pkgs, 5);
    // the root's dev-dependency is built, an outside crate's is not; a weak feature turns on no dependency
    assert_eq!(
        a.keys().copied().collect::<Vec<_>>(),
        [(0, false), (3, false), (5, false)]
    );
    let b = resolved(&pkgs, 6);
    let on = |u: (usize, bool)| b[&u].iter().map(String::as_str).collect::<Vec<_>>();
    // `a`'s dev-dependency is not `b`'s; the build-dependency and the proc macro's are the host's; `cfg(windows)` is not kept
    assert_eq!(on((0, false)), ["u"]);
    assert_eq!(on((0, true)), ["default", "f", "h"]);
    assert!(b.contains_key(&(2, true)));
    // `default` is named only where the package declares it: `a` declares none
    assert!(b[&(5, false)].is_empty());
    // `x` for the target differs between `a` and `b`
    let got = problems(&pkgs);
    assert_eq!(got.len(), 1, "{got:#?}");
    assert!(got[0].starts_with("x 1.0.0: the gate's test builds compile it with 2 feature sets - [default, f] for 1 (`gate/crates/a`); [u] for 1"));
}

#[test]
fn more_than_three_roots_are_shown_as_three_and_a_host_split_is_named_so() {
    let mut pkgs: Vec<Package> = vec![("s", None, false, &[("default", &[])], vec![])];
    let names = ["c1", "c2", "c3", "c4", "c5"];
    let dirs = [
        "rust/gate/crates/c1",
        "rust/gate/crates/c2",
        "rust/gate/crates/c3",
        "rust/gate/crates/c4",
        "rust/gate/crates/c5",
    ];
    for (i, (name, dir)) in names.iter().zip(dirs).enumerate() {
        let default = i > 0;
        pkgs.push((
            *name,
            Some(dir),
            false,
            &[],
            vec![("s", json!("build"), false, default, &[], Value::Null, true)],
        ));
    }
    let got = problems(&graph(&meta(&pkgs), "/top"));
    assert_eq!(got.len(), 1, "{got:#?}");
    assert!(got[0].starts_with(
        "s 1.0.0 built for the host (a build script's or a proc macro's): the gate's test builds compile it with 2 feature sets - [] \
         for 1 (`gate/crates/c1`); [default] for 4 (`gate/crates/c2`, `gate/crates/c3`, `gate/crates/c4`, ...)"
    ), "{}", got[0]);
}

// An edge to a package the metadata does not list is passed over; a feature naming an optional dependency's feature (`z/q`, not
// weak) turns on the dependency, its own feature of the same name where the package declares one, and the feature named.
#[test]
fn an_unlisted_edge_is_passed_over_and_an_optional_dependencys_own_feature_turned_on() {
    let opt = ("z", Value::Null, true, false, &[][..], Value::Null, true);
    let mut m = meta(&[
        (
            "strong",
            None,
            false,
            &[("g", &["z/q"]), ("z", &["dep:z"])],
            vec![opt],
        ),
        ("z", None, false, &[("q", &[])], vec![]),
        (
            "a",
            Some("rust/gate/crates/a"),
            false,
            &[],
            vec![plain("strong", &["g"])],
        ),
    ]);
    m["resolve"]["nodes"][2]["deps"]
        .as_array_mut()
        .unwrap()
        .push(json!({"pkg": "nowhere", "dep_kinds": [{"kind": null, "target": null}]}));
    let pkgs = graph(&m, "/top");
    let a = resolved(&pkgs, 2);
    let on = |u: (usize, bool)| a[&u].iter().map(String::as_str).collect::<Vec<_>>();
    assert_eq!(on((0, false)), ["g", "z"]);
    assert_eq!(on((1, false)), ["q"]);
}

#[test]
fn every_test_build_of_the_gate_compiles_an_outside_library_with_one_feature_set() {
    let top = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../../..")
        .canonicalize()
        .unwrap();
    let cargo = env!("CARGO");
    let rustc = std::path::Path::new(cargo).with_file_name("rustc");
    let version = std::process::Command::new(&rustc)
        .arg("-vV")
        .output()
        .unwrap();
    let version = String::from_utf8_lossy(&version.stdout).into_owned();
    let host = version
        .lines()
        .find_map(|l| l.strip_prefix("host: "))
        .unwrap();
    let out = std::process::Command::new(cargo)
        .args([
            "metadata",
            "--offline",
            "--locked",
            "--format-version",
            "1",
            "--filter-platform",
            host,
            "--manifest-path",
        ])
        .arg(top.join("rust/Cargo.toml"))
        .output()
        .unwrap();
    let err = String::from_utf8_lossy(&out.stderr);
    assert!(out.status.success(), "{err}");
    let meta: Value = serde_json::from_slice(&out.stdout).unwrap();
    let pkgs = graph(&meta, &top.display().to_string());
    // the resolver reaches the outside crates: `checks` itself builds `serde_json` with the workspace's features
    let checks = pkgs
        .iter()
        .position(|p| p.dir == "rust/gate/crates/checks")
        .unwrap();
    let json = pkgs
        .iter()
        .position(|p| p.label.starts_with("serde_json "))
        .unwrap();
    assert!(resolved(&pkgs, checks)[&(json, false)].contains("float_roundtrip"));
    assert!(pkgs.iter().filter(|p| super::of_the_gate(&p.dir)).count() > 30);
    assert_eq!(problems(&pkgs), Vec::<String>::new());
}
