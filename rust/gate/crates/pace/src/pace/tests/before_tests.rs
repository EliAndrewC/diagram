// What had been compiled before: S1 changed nothing in Rust, so all it compiled of ours was needless or came of others' new texts.

use serde_json::{json, Value};

use super::{figures, unit, World, KNOWN, MOVED, T0};

// The needless seconds of S1, whatever the settings and of the same ones, after the builds of `earlier` by others and `own` of its own, each a
// tree and its crates, a build every two minutes.
fn needless(tag: &str, earlier: &[(&str, Vec<Value>)], own: &[Vec<Value>]) -> (f64, f64) {
    let w = World::new(tag);
    // tests stand on more than their crate does
    let text = "[package]\nname = \"l7r_text\"\n\n[dependencies]\n\n[dev-dependencies]\nl7r_kit = { path = \"../kit\" }\n";
    w.file("rust/shared/text/Cargo.toml", text);
    w.file(
        "rust/shared/kit/Cargo.toml",
        "[package]\nname = \"l7r_kit\"\n",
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
            plain("l7r_top", "t", 40.0),
            plain("l7r_low", "l", 20.0),
            plain("l7r_text", text, 5.0),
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
    let top = || vec![plain("l7r_top", "t", 40.0)];
    let mut served = plain("l7r_text", "b", 1.0);
    served["served"] = json!(true);
    let text = vec![plain("l7r_text", "a", 5.0)];
    let stood = [("b1", text), ("b1", top()), ("b2", vec![served])];
    assert_eq!(needless("pace-stood", &stood, &[top()]), (0.0, 0.0));
    // a crate that a tree made none of had stood there unchanged, which tells no difference
    assert_eq!(needless("pace-untold", &stood[..2], &[top()]), (40.0, 40.0));
}

// Catches a crate compiled again under other settings passed as due, or said to be one that the shared build could have served.
// Asserts TARGET_TIME_RATCHETED.finished_tasks_looked_at.
#[test]
fn other_settings_are_needless_and_no_kept_build_serves_them() {
    let earlier = [("b1", vec![plain("l7r_text", "a", 5.0)])];
    let mut featured = plain("l7r_text", "a", 7.0);
    featured["features"] = json!(["testkit"]);
    let own = vec![unit("l7r_text", "a", "opt 1", 9.0, "none"), featured];
    assert_eq!(needless("pace-set", &earlier, &[own]), (16.0, 0.0));
}

// Catches a crate's tests called needless though a crate that they alone stand on has a new text, and the crate itself called due for it.
// Asserts TARGET_TIME_RATCHETED.finished_tasks_looked_at.
#[test]
fn tests_stand_on_what_their_crate_does_not() {
    let over = |kit: &str| {
        let mut tests = plain("l7r_text", "a", 30.0);
        tests["kind"] = json!("test-lib-l7r_text");
        vec![
            plain("l7r_kit", kit, 3.0),
            tests,
            plain("l7r_text", "a", 5.0),
        ]
    };
    let earlier = [("b1", over("k"))];
    assert_eq!(needless("pace-kit", &earlier, &[over("n")]), (5.0, 5.0));
}
