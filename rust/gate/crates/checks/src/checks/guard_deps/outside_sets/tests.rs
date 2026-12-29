// The resolver over seeded metadata, the gate's split told and its mends passed.

use serde_json::{json, Value};

use super::{graph, judged, metadata, resolved, Pkg, FAMILIES};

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

// The packages as `cargo metadata` gives them.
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

// What the scan says of the gate's family.
fn problems(pkgs: &[Pkg]) -> Vec<String> {
    super::problems(pkgs, &FAMILIES[0])
}

fn plain<'a>(to: &'a str, features: &'a [&'a str]) -> Entry<'a> {
    (to, Value::Null, false, true, features, Value::Null, true)
}

// One outside library in two sets: `gate` names `aho` with `default`, `lane` reaches it through `rx`'s optional dependency by name.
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
            "building_maps",
            Some("rust/building_maps"),
            false,
            &[],
            vec![("aho", Value::Null, false, false, &[][..], Value::Null, true)],
        ),
    ]);
    graph(&m, "/top")
}

// Asserts RUST_BUILD_SETTINGS.one_feature_set.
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

// Asserts RUST_BUILD_SETTINGS.one_feature_set.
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

// Would catch a scan that stayed green where the resolver no longer reached the outside crates, or judged a handful of crates for all.
// Asserts CHECK_PROVEN_TO_FIRE.subjects_counted.
#[test]
fn a_graph_too_small_to_be_the_gate_s_is_named() {
    let said = judged(&json!({"packages": [], "resolve": {"nodes": []}}), "/top").join("\n");
    for part in [
        "only 0 crates of the gate",
        "only 0 crates of the guard",
        "does not reach serde_json",
    ] {
        assert!(said.contains(part), "{said}");
    }
}

// The count alone is told where the resolver does reach `serde_json` from the checks crate with the workspace's feature.
#[test]
fn a_graph_whose_checks_crate_reaches_serde_json_is_not_told_the_resolver_fell_short() {
    let m = meta(&[
        (
            "serde_json",
            None,
            false,
            &[("float_roundtrip", &[])],
            vec![],
        ),
        (
            "checks",
            Some("rust/gate/crates/checks"),
            false,
            &[],
            vec![plain("serde_json", &["float_roundtrip"])],
        ),
    ]);
    let said = judged(&m, "/top");
    assert_eq!(said.len(), 2, "{said:?}");
    assert!(said[0].starts_with("only 1 crates of the gate"));
    assert!(said[1].starts_with("only 0 crates of the guard"));
}

// The first crate of the family names `mem` itself; `held` reaches it through `rx`, and through what `held_too` names.
fn split_below_the_base(family: usize, held: &str, held_too: Vec<Entry<'static>>) -> Vec<String> {
    let rx_mem = (
        "mem",
        Value::Null,
        false,
        false,
        &["std"][..],
        Value::Null,
        true,
    );
    let mut held_deps = vec![plain("rx", &[])];
    held_deps.extend(held_too);
    let m = meta(&[
        (
            "mem",
            None,
            false,
            &[("default", &["std"]), ("std", &[])],
            vec![],
        ),
        ("rx", None, false, &[], vec![rx_mem]),
        (
            "base",
            Some(["rust/gate", "rust/guard/shared/base"][family]),
            false,
            &[],
            vec![plain("rx", &[]), plain("mem", &[])],
        ),
        ("held", Some(held), false, &[], held_deps),
    ]);
    super::problems(&graph(&m, "/top"), &FAMILIES[family])
}

// Would catch the guard's family left unjudged, as it was when a crate split out below the base compiled every library over `memchr` a
// second time. The same split between the guard and a crate of another family is no fault: no run joins the two.
// Asserts RUST_BUILD_SETTINGS.one_feature_set.
#[test]
fn a_guard_crate_split_out_below_the_base_is_told_and_its_mends_and_another_family_pass() {
    let below = "rust/guard/shared/held";
    let got = split_below_the_base(1, below, vec![]);
    assert_eq!(got.len(), 1, "{got:#?}");
    let told = "mem 1.0.0: the guard's test builds compile it with 2 feature sets - [default, std] for 1 (`guard/shared/base`); [std] for 1 \
                (`guard/shared/held`)";
    assert!(got[0].starts_with(told), "{got:#?}");
    let dev = |to| (to, json!("dev"), false, true, &[][..], Value::Null, true);
    for (dir, too) in [
        (below, vec![dev("mem")]),
        (below, vec![dev("base")]),
        ("rust/gate/crates/held", vec![]),
    ] {
        assert_eq!(split_below_the_base(1, dir, too), Vec::<String>::new());
    }
}

// Would catch the gate's programs passed over: a run joins them with the gate, and the scan once judged `rust/gate/crates` alone.
// Asserts RUST_BUILD_SETTINGS.one_feature_set.
#[test]
fn a_program_of_the_gate_is_judged_with_it() {
    let got = split_below_the_base(0, "rust/gate/programs/held", vec![]);
    assert_eq!(got.len(), 1, "{got:#?}");
    assert!(got[0].contains("[std] for 1 (`gate/programs/held`)"));
}

// `cargo metadata`'s words are read as JSON, and a run that failed says why.
#[test]
fn the_metadata_is_read_and_a_failed_run_s_words_are_told() {
    use std::os::unix::process::ExitStatusExt;
    let said = |code: i32, out: &str, err: &str| {
        let answer = std::process::Output {
            status: std::process::ExitStatus::from_raw(code << 8),
            stdout: out.as_bytes().to_vec(),
            stderr: err.as_bytes().to_vec(),
        };
        let given = move |_: &std::process::Command, _: &str| Some(answer.clone());
        let before = karo_os::spawn::answering(Some(std::rc::Rc::new(given)));
        let got = metadata(std::path::Path::new("/top"));
        karo_os::spawn::answering(before);
        got
    };
    assert_eq!(said(0, "{\"a\": 1}", ""), Ok(json!({"a": 1})));
    assert_eq!(said(101, "", "no lock\n"), Err("no lock".to_owned()));
    assert!(said(0, "not json", "").is_err());
}
