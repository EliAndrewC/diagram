// What had been compiled before: S1 changed nothing in Rust, so all it compiled of ours was needless or came of others' new texts.

use serde_json::{json, Value};

use super::{figures, unit, World, KNOWN, MOVED, NEW_TEXT, T0};

// The needless seconds of S1, whatever the settings and of the same ones, after the builds of `earlier` by others and `own` of its own, each a
// tree and its crates, a build every two minutes.
fn needless(tag: &str, earlier: &[(&str, Vec<Value>)], own: &[Vec<Value>]) -> (f64, f64) {
    let w = World::new(tag);
    // tests stand on more than their crate does
    let text = "[package]\nname = \"karo_text\"\n\n[dependencies]\n\n[dev-dependencies]\nkaro_kit = { path = \"../kit\" }\n";
    w.file("rust/shared/text/Cargo.toml", text);
    w.file(
        "rust/shared/kit/Cargo.toml",
        "[package]\nname = \"karo_kit\"\n",
    );
    w.commit("the crates that tests alone stand on");
    w.file("docs/x.md", "words\n");
    w.commit("S1: words");
    w.finished("standalone", "S1", "2026-12-26T07:50:00Z", 20);
    let others = earlier.iter().map(|(tree, units)| ("S9", *tree, units));
    let all = others.chain(own.iter().map(|units| ("S1", "b2", units)));
    for (n, (task, tree, units)) in (1..).zip(all) {
        w.line((task, tree), "build", 2 * n, &json!({"units": units}));
    }
    let look = w.look(T0);
    let of = |k: &str| figures(&look)[k].as_f64().unwrap();
    (of(MOVED), of(KNOWN))
}

fn plain(name: &str, text: &str, secs: f64) -> Value {
    unit(name, text, "opt 0", secs, "none")
}

// Catches a library held by its own text alone: one compiled again over a crate with a new text, at any depth, is due (S2073's 1,012 s on
// 2026-12-27, of which 26 were needless), and one compiled again over texts that had stood together before is not.
// Asserts TARGET_TIME_RATCHETED.finished_tasks_looked_at.
#[test]
fn a_library_over_a_new_text_was_not_compiled_before() {
    let over = |text: &str| {
        vec![
            plain("karo_top", "t", 40.0),
            plain("karo_low", "l", 20.0),
            plain("karo_text", text, 5.0),
        ]
    };
    let first = [("b1", over("a"))];
    assert_eq!(needless("pace-new", &first, &[over("b")]), (0.0, 0.0));
    let both = [("b1", over("a")), ("b3", over("b"))];
    assert_eq!(needless("pace-old", &both, &[over("b")]), (65.0, 65.0));
    // its own tree's earlier builds count too, and a text put back is one that had stood
    let again = [over("b"), over("a")];
    assert_eq!(needless("pace-back", &first, &again), (65.0, 65.0));
}

// Catches the text of a crate below asked of the line alone: what another task made in the tree, or the cache served, stands there still.
// Asserts TARGET_TIME_RATCHETED.finished_tasks_looked_at.
#[test]
fn the_texts_below_are_those_the_tree_last_made() {
    let top = || vec![plain("karo_top", "t", 40.0)];
    let mut served = plain("karo_text", "b", 1.0);
    served["served"] = json!(true);
    let text = vec![plain("karo_text", "a", 5.0)];
    let stood = [("b1", text), ("b1", top()), ("b2", vec![served])];
    assert_eq!(needless("pace-stood", &stood, &[top()]), (0.0, 0.0));
    // a crate that a tree made none of had stood there unchanged, which tells no difference
    assert_eq!(needless("pace-untold", &stood[..2], &[top()]), (40.0, 40.0));
}

// Catches a crate compiled again under other settings passed as due, or said to be one that the shared build could have served.
// Asserts TARGET_TIME_RATCHETED.finished_tasks_looked_at.
#[test]
fn other_settings_are_needless_and_no_kept_build_serves_them() {
    let earlier = [("b1", vec![plain("karo_text", "a", 5.0)])];
    let mut featured = plain("karo_text", "a", 7.0);
    featured["features"] = json!(["testkit"]);
    let own = vec![unit("karo_text", "a", "opt 1", 9.0, "none"), featured];
    assert_eq!(needless("pace-set", &earlier, &[own]), (16.0, 0.0));
}

// Catches a crate's tests called needless though a crate that they alone stand on has a new text, and the crate itself called due for it.
// Asserts TARGET_TIME_RATCHETED.finished_tasks_looked_at.
#[test]
fn tests_stand_on_what_their_crate_does_not() {
    let over = |kit: &str| {
        let mut tests = plain("karo_text", "a", 30.0);
        tests["kind"] = json!("test-lib-karo_text");
        vec![
            plain("karo_kit", kit, 3.0),
            tests,
            plain("karo_text", "a", 5.0),
        ]
    };
    let earlier = [("b1", over("k"))];
    assert_eq!(needless("pace-kit", &earlier, &[over("n")]), (5.0, 5.0));
}

// The seconds of S1, which changed `karo_guard`: needless, and due to others' new texts. Its tree built `karo_text` over `karo_guard` of the text
// `guard`, as the manifests of the branch no longer have it, for the reason `why`; another's had built both so before.
fn over_a_dependency_gone(tag: &str, path: &str, guard: &str, why: &str) -> (f64, f64) {
    let w = World::new(tag);
    w.file(path, "words\n");
    w.commit("S1: a change");
    w.finished("standalone", "S1", "2026-12-26T07:50:00Z", 20);
    let over = |guard: &str, why: &str| {
        let text = unit("karo_text", "t", "opt 0", 40.0, why);
        json!({"units": [plain("karo_guard", guard, 5.0), text, unit("karo_low", "l", "opt 0", 20.0, "dep karo_text")]})
    };
    w.line(("S9", "b1"), "build", 1, &over("a", "dep karo_guard"));
    w.line(("S1", "b2"), "build", 5, &over(guard, why));
    let look = w.look(T0);
    let of = |k: &str| figures(&look)[k].as_f64().unwrap();
    (of(MOVED), of(NEW_TEXT))
}

// Catches a build judged by the branch's manifests where its tree had others: S2370 changed `karo_held_git`, and was charged 1,105 s on 2026-12-28 for
// the crates over it, since S2363 had taken the dependency out before S2370's commit. A task that changed neither is due them by a new text below.
// Asserts TARGET_TIME_RATCHETED.finished_tasks_looked_at.
#[test]
fn a_build_is_judged_by_the_dependencies_its_tree_had() {
    let own = "rust/guard/src/lib.rs";
    let gone = "dep karo_guard";
    let of = over_a_dependency_gone;
    assert_eq!(of("pace-gone-own", own, "b", gone), (0.0, 0.0));
    // no reason names the dependency, so nothing tells that it stood there: the crates are needless as before
    assert_eq!(of("pace-gone-untold", own, "b", "none"), (60.0, 0.0));
    // others' change, first compiled here, and then one that had stood before
    let words = "docs/x.md";
    assert_eq!(of("pace-gone-new", words, "b", gone), (0.0, 65.0));
    assert_eq!(of("pace-gone-old", words, "a", gone), (65.0, 0.0));
}

// Catches a dependency that a crate's tests alone had given to the crate itself, and a reason that names the crate or one not ours taken for one.
// Asserts TARGET_TIME_RATCHETED.finished_tasks_looked_at.
#[test]
fn a_dependency_of_the_tests_is_none_of_the_crate_s() {
    let w = World::new("pace-gone-tests");
    w.file("rust/guard/src/lib.rs", "// one\n");
    w.commit("S1: guard");
    w.finished("standalone", "S1", "2026-12-26T07:50:00Z", 20);
    let units = |tests: &str| {
        let mut of = unit("karo_text", "t", "opt 0", 30.0, tests);
        of["kind"] = json!("test-lib-karo_text");
        let itself = unit("karo_text", "t", "opt 0", 5.0, "dep karo_text");
        let outside = unit("karo_low", "l", "opt 0", 3.0, "dep serde_core");
        json!({"units": [of, itself, outside]})
    };
    w.line(("S9", "b1"), "build", 1, &units("none"));
    w.line(("S1", "b2"), "build", 5, &units("dep karo_guard"));
    let look = w.look(T0);
    assert_eq!(figures(&look)[MOVED], json!(8.0));
}
