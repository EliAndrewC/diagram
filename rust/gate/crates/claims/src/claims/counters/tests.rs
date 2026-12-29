// The clear of a unit that only gained counters: such a unit is the base's version, and anything else is changed code. Then the clear end
// to end on a scratch repository.

use serde_json::{json, Value};

use super::counter_only;
use crate::claims::tests::{claims, fixture};
use crate::claims::units::{all_rust_units, rust_units, Unit};
use karo_gate_core::ci::fixtures::{commit_all, git, put};

const BASE: &str = "// Research: the reach - NONE: plumbing
pub fn reach(counts: &mut Counts, xs: &[u32]) -> u32 {
    let n = xs.len();
    tally(counts, \"read@reach\", n as u64);
    n as u32
}
";

fn unit(src: &str) -> Unit {
    rust_units(src, "rust/phases/src/x.rs").1.remove(0)
}

// Is `now` the base with counters only added, the row recorded at the base's code?
fn only(now: &str) -> bool {
    let u = unit(now);
    let claim = u.claims[0].clone();
    let was = unit(BASE).code(&claim);
    let mut none = |_: &str| String::new();
    counter_only(BASE, now, &u, &claim, Some(&was), &mut none)
}

fn with(line: &str) -> String {
    BASE.replace("    n as u32\n", &format!("{line}\n    n as u32\n"))
}

#[test]
fn a_unit_that_only_gained_counters_is_its_base() {
    // Asserts RESEARCH_CLAIMS_CHECKED.counter_only_cleared.
    for added in [
        "    tally(counts, \"test@reach\", 2 * xs.len() as u64 + n as u64);",
        "    crate::counts::tally(\n        &mut out.counts,\n        \"write@reach\",\n        (n + 3) * 4 as usize,\n    ); // a comment",
        "    add(counts, \"pt_test@reach\", n as u64);",
        "    self.counts.add(\"candidate@reach\", self.ring.len());",
        "    crate::counts::merge(&mut s.counts, &counts);",
        "    tally(counts, \"read@reach\", before.0 as u64);",
        "    #[cfg(feature = \"counters\")]\n    {\n        let k = expensive(xs);\n        counts.0.insert(k, 1);\n    }",
        "    #[cfg(feature = \"counters\")]\n    eprintln!(\"{n}\");",
        "    #[cfg(feature = \"counters\")]\n    let k = vec![1, 2];",
    ] {
        let now = format!("use crate::counts::tally as add;\n{}", with(added));
        assert!(only(&now), "{added}");
    }
    // the base's own counter kept in place, a second copy added
    assert!(only(&with("    tally(counts, \"read@reach\", n as u64);")));
}

#[test]
fn anything_else_is_code() {
    // Asserts RESEARCH_CLAIMS_CHECKED.counter_only_cleared.
    for added in [
        "    tally(counts, \"read@reach\", n - 1);", // a `-` may underflow
        "    tally(counts, \"read@reach\", xs[0] as u64);", // indexing may panic
        "    tally(counts, \"read@reach\", f(n));",  // a call runs code
        "    tally(counts, \"read@reach\", n.pow(2));", // a method other than `len`
        "    tally(counts, \"read@reach\", n as f64);", // a float cast
        "    tally(counts, \"not a key\", n);",      // a key out of the counters' form
        "    tally(other, \"read@reach\", n);",      // a place that is not the counts
        "    tally(counts, \"read@reach\");",        // the wrong arity
        "    merge(&mut s.counts, &counts, 3);",
        "    tally(&mut 3, \"read@reach\", n);",
        "    merge(&mut s.counts, f());",
        "    counts.add(\"read@reach\", n, 1);",
        "    counts.adds(\"read@reach\", n);",
        "    other.add(\"read@reach\", n);",
        "    log(counts, \"read@reach\", n);", // not a counter function
        "    let t = tally(counts, \"read@reach\", n);", // not at a statement's start
        "    if n > 2 { tally(counts, \"read@reach\", n); }", // a new branch around it
        "    tally(counts, \"read@reach\", n)", // not ended by `;`
        "    tally(counts, \"read@reach\", (n", // never closed
        "    tally(counts, \"read@reach\", (n - 1));",
        "    tally(counts, \"read@reach\", n as);",
        "    tally(counts, \"read@reach\", n as u64 as);",
        "    tally(counts, \"read@reach\", );",
        "    tally(counts, \"read@reach\", n.len(1));",
        "    a::b;",
        "    x.0;",
        "    tally[0];",
        "    #[cfg(feature = \"counters\")]\n    let k = (1",
        "    #[cfg(feature = \"counters\")]\n    {",
        // a gated `for` or `if` ends at its block: the statement after it is code
        "    #[cfg(feature = \"counters\")]\n    for x in xs { counts.0.insert(x, 1); }\n    let n = n + 1;",
        "    #[cfg(feature = \"counters\")]\n    if n > 0 { eprintln!(\"{n}\"); }\n    #[cfg(not(feature = \"counters\"))]\n    let _ = n;",
    ] {
        assert!(!only(&with(added)), "{added}");
    }
    // a base counter removed, or rewritten
    assert!(!only(
        &BASE.replace("    tally(counts, \"read@reach\", n as u64);\n", "")
    ));
    assert!(!only(&BASE.replace("n as u64);", "n as u64 * 2);")));
    // the recorded version is not the base's; the unit gone from either side
    let u = unit(BASE);
    let claim = u.claims[0].clone();
    let mut none = |_: &str| String::new();
    assert!(!counter_only(
        BASE,
        BASE,
        &u,
        &claim,
        Some("another"),
        &mut none
    ));
    assert!(!counter_only(
        "pub fn other() {}\n",
        BASE,
        &u,
        &claim,
        None,
        &mut none
    ));
    assert!(!counter_only(BASE, "", &u, &claim, None, &mut none));
}

// Catches an added counter that reads a constant cleared as if it read nothing: what it counts moves with the constant, so the edit is
// one like any other. The constant may be one the unit reads already, another crate's, or read inside a gated block.
#[test]
fn an_added_counter_that_reads_a_constant_is_code() {
    // Asserts RESEARCH_CLAIMS_CHECKED.counter_only_cleared.
    for added in [
        "    tally(counts, \"test@reach\", BINS as u64);",
        "    tally(counts, \"test@reach\", 2 * (n + BINS) as u64);",
        "    self.counts.add(\"test@reach\", RING.len());",
        "    #[cfg(feature = \"counters\")]\n    eprintln!(\"{}\", karo_other::BINS);",
        "    #[cfg(feature = \"counters\")]\n    eprintln!(\"{BINS}\");",
        "    #[cfg(feature = \"counters\")]\n    eprintln!(\"at {n:>WIDTH$} of\");",
        "    #[cfg(feature = \"counters\")]\n    {\n        for k in 0..BINS { counts.0.insert(k, 1); }\n    }",
    ] {
        assert!(!only(&with(added)), "{added}");
    }
    // capitals outside a string's braces name nothing
    assert!(only(&with(
        "    #[cfg(feature = \"counters\")]\n    eprintln!(\"BINS {n}\");"
    )));
    // the base's own counter reads one: it stands, a plain counter added beside it clears, and a second copy of it is owed
    let base = BASE.replace("n as u64);", "BINS as u64);");
    let judged = |added: &str| {
        let now = base.replace("    n as u32\n", &format!("{added}\n    n as u32\n"));
        let u = unit(&now);
        let claim = u.claims[0].clone();
        let was = unit(&base).code(&claim);
        counter_only(&base, &now, &u, &claim, Some(&was), &mut |_| String::new())
    };
    assert!(judged("    tally(counts, \"test@reach\", n as u64);"));
    assert!(!judged("    tally(counts, \"read@reach\", BINS as u64);"));
}

fn index(root: &std::path::Path) -> Value {
    serde_json::from_str(
        &std::fs::read_to_string(root.join("docs/generated/claims-index.json")).unwrap(),
    )
    .unwrap()
}

// The rows are written as a check records them, their code the base's, so that no round of checks need be run.
#[test]
fn the_clear_records_a_rust_claim() {
    // Asserts RESEARCH_CLAIMS_CHECKED.counter_only_cleared.
    let root = fixture("claims-counters-rs");
    let path = "rust/phases/src/lib.rs";
    let lib = std::fs::read_to_string(root.join(path)).unwrap();
    let counted = lib.replace(
        "    x + GAP + y\n",
        "    tally(counts, \"read@reach\", 2);\n    x + GAP + y\n",
    );
    put(&root, path, &counted);
    commit_all(&root, "a counter");
    git(&root, &["update-ref", "refs/remotes/origin/main", "HEAD"]);
    let mut idx = serde_json::Map::new();
    // recorded as a check records them: each core holds the constants it reads
    for (u, _) in all_rust_units(&root, "", true).unwrap() {
        for c in &u.claims {
            idx.insert(u.key(c), json!({"code": u.code(c), "verdict": "IN-STEP"}));
        }
    }
    put(
        &root,
        "docs/generated/claims-index.json",
        &Value::Object(idx).to_string(),
    );
    let gained = counted.replace(
        "    x + GAP + y\n",
        "    tally(counts, \"test@reach\", y as u64);\n    x + GAP + y\n",
    );
    put(&root, path, &gained.replace("a[1] + 42", "a[1] + 43"));
    let got = claims(&root, &["owed"]);
    assert_eq!(got.code, 0, "{}", got.stderr);
    assert!(got.stdout.contains("claims-owed: 1 claim(s) cleared without a triage - their units only gained counter blocks"), "{}", got.stdout);
    let idx = index(&root);
    assert_eq!(
        idx["rust/phases/src/lib.rs::reach#reach"]["cleared"],
        "counter-only (feature 446)"
    );
    assert!(idx["rust/phases/src/lib.rs::Thing.m#method guess"]
        .get("cleared")
        .is_none());
    assert!(
        got.stdout
            .contains("code triage      rust/phases/src/lib.rs::Thing.m#method guess"),
        "{}",
        got.stdout
    );
}

// A counter added beside a changed constant that the unit reads is changed code. The base version's core is rebuilt with the constants'
// values now, so it does not match the recorded code, taken at the old value, and the claim is owed.
#[test]
fn a_counter_beside_a_changed_constant_is_not_cleared() {
    // Asserts RESEARCH_CLAIMS_CHECKED.counter_only_cleared.
    let root = fixture("claims-counters-const");
    let path = "rust/phases/src/lib.rs";
    let lib = std::fs::read_to_string(root.join(path)).unwrap();
    let mut idx = serde_json::Map::new();
    for (u, _) in all_rust_units(&root, "", true).unwrap() {
        for c in &u.claims {
            idx.insert(u.key(c), json!({"code": u.code(c), "verdict": "IN-STEP"}));
        }
    }
    put(
        &root,
        "docs/generated/claims-index.json",
        &Value::Object(idx).to_string(),
    );
    let counted = lib.replace(
        "    x + GAP + y\n",
        "    tally(counts, \"read@reach\", 2);\n    x + GAP + y\n",
    );
    put(
        &root,
        path,
        &counted.replace("GAP: f64 = 12.0", "GAP: f64 = 13.0"),
    );
    // the same counter with the constant as it was clears: `the_clear_records_a_rust_claim`
    let got = claims(&root, &["owed"]).stdout;
    assert!(!got.contains("cleared without a triage"));
    assert!(got.contains("code triage      rust/phases/src/lib.rs::reach#reach"));
}

// At a hand-in the clear reads the base's version. There the unit's code was changed by another task's staged work, and its row was
// recorded at that code, so the version at the merge base is not the recorded one, and the work's added counter clears only from the base.
#[test]
fn at_a_hand_in_the_clear_reads_the_base_s_version() {
    // Asserts RESEARCH_CLAIMS_CHECKED.counter_only_cleared.
    let root = fixture("claims-counters-hand-in");
    let path = "rust/phases/src/lib.rs";
    let lib = std::fs::read_to_string(root.join(path)).unwrap();
    let staged = lib.replace("x + GAP + y\n", "x + GAP + y + 1.0\n");
    put(&root, path, &staged);
    let mut idx = serde_json::Map::new();
    for (u, _) in all_rust_units(&root, "", true).unwrap() {
        for c in &u.claims {
            idx.insert(u.key(c), json!({"code": u.code(c), "verdict": "IN-STEP"}));
        }
    }
    put(
        &root,
        "docs/generated/claims-index.json",
        &Value::Object(idx).to_string(),
    );
    let base = commit_all(&root, "another task's staged batch");
    let counted = staged.replace(
        "    x + GAP + y + 1.0\n",
        "    tally(counts, \"read@reach\", 2);\n    x + GAP + y + 1.0\n",
    );
    put(&root, path, &counted);
    git(&root, &["add", "-A"]);
    let cleared = "claims-owed: 1 claim(s) cleared without a triage";
    let got = claims(&root, &["owed"]);
    assert!(!got.stdout.contains(cleared), "{}", got.stdout);
    let at = karo_gate_core::delta_base::with(base.trim(), || claims(&root, &["owed"]));
    assert!(at.stdout.contains(cleared), "{}", at.stdout);
}
