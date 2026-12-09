//! `--delta` (477 T292, `make builder-checks`): the check's problems the tree's delta names, and no other - a new setting uncited, a
//! stale baseline row a removal leaves and an ident's own file changed refused at the builder; another task's red left to the landing.

use super::{cite, ident, run, GOOD};
use crate::checks::process_idents::settings::BASELINE;
use crate::checks::tests::{based, commit, put, repo};

#[test]
fn the_delta_form_refuses_what_the_delta_names_and_leaves_the_rest_to_the_landing() {
    let root = repo("pi-delta");
    ident(&root, "SOME_RULE", GOOD);
    // another task's red, standing at the base
    put(&root, "rust/gate/old.rs", "pub const OLD: u32 = 4;\n");
    put(&root, "rust/gate/gone.rs", "pub const GONE: u32 = 5;\n");
    put(
        &root,
        BASELINE,
        "{\"file\":\"rust/gate/gone.rs\",\"name\":\"GONE\",\"kind\":\"rust\",\"init\":\"5\"}\n",
    );
    commit(&root);
    based(&root);
    let clean = run(&root, &["--delta"]);
    assert_eq!(
        (clean.code, clean.stdout.as_str()),
        (0, "check-process-idents: no problem in the delta's 0 file(s); 1 elsewhere, the landing's\n"),
        "{}",
        clean.stderr
    );
    // a new setting uncited, in an untracked file
    put(&root, "rust/gate/new.rs", "pub const NEW: u32 = 6;\n");
    let out = run(&root, &["--delta"]);
    assert_eq!(out.code, 1, "{}", out.stdout);
    assert!(
        out.stderr
            .contains("rust/gate/new.rs:1: the setting NEW (6)"),
        "{}",
        out.stderr
    );
    assert!(!out.stderr.contains("old.rs"), "{}", out.stderr);
    assert!(
        out.stderr.ends_with("check-process-idents: 1 problem(s) in the delta's 1 file(s); 1 elsewhere, the landing's\n"),
        "{}",
        out.stderr
    );
    put(
        &root,
        "rust/gate/new.rs",
        &format!("{}pub const NEW: u32 = 6;\n", cite("///", "NONE")),
    );
    assert_eq!(run(&root, &["--delta"]).code, 0);
    // the stale baseline row a removal leaves (T269's DEFAULT_HANDOVER_AT)
    put(&root, "rust/gate/gone.rs", "fn f() {}\n");
    let stale = run(&root, &["--delta"]);
    assert!(
        stale.code == 1
            && stale
                .stderr
                .contains(&format!("{BASELINE} lists rust/gate/gone.rs GONE (5)")),
        "{}",
        stale.stderr
    );
    put(&root, "rust/gate/gone.rs", "pub const GONE: u32 = 5;\n");
    // an ident's own file changed: its problems name the ident, not the file
    put(
        &root,
        "docs/process/SOME_RULE/ident.json",
        &GOOD.replace("{\"label\"", "{\"summary\": \"\", \"label\""),
    );
    let card = run(&root, &["--delta"]);
    assert!(
        card.code == 1 && card.stderr.contains("SOME_RULE's summary is empty"),
        "{}",
        card.stderr
    );
    assert!(!card.stderr.contains("old.rs"), "{}", card.stderr);
}

#[test]
fn a_path_or_ident_is_named_only_whole() {
    use crate::checks::process_idents::named;
    let delta = vec![
        "rust/a.rs".to_owned(),
        "docs/process/SOME_RULE/ident.json".to_owned(),
    ];
    assert!(named("rust/a.rs:3: the setting X (1)", &delta));
    assert!(named("x.jsonl lists rust/a.rs X (1), gone", &delta));
    assert!(!named("rust/a.rs.bak:3: the setting X (1)", &delta));
    assert!(!named("crust/a.rs:3: the setting X (1)", &delta));
    assert!(named("SOME_RULE's summary is empty", &delta));
    assert!(named("docs/process/SOME_RULE/ has no history.md", &delta));
    assert!(!named("SOME_RULE_TWO's summary is empty", &delta));
}
