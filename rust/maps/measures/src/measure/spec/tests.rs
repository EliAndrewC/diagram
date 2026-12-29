// The command: each past measurement of the maps by its feature and name, and a failure's exit 1.

use super::cli;

fn words(w: &[&str]) -> Vec<String> {
    w.iter().map(|s| (*s).to_owned()).collect()
}

#[test]
fn an_unknown_measurement_is_refused_with_the_list() {
    let dir = crate::checks::scratch("maps-spec-door");
    for asked in [
        &[][..],
        &["238"],
        &["238", "nope"],
        &["999", "inventory-shares"],
    ] {
        let r = cli(&words(asked), &dir, &dir);
        assert_eq!(r.code, 2);
        assert!(r.stderr.contains("238 inventory-shares"));
    }
}

#[test]
fn a_raise_is_exit_one_with_what_it_printed_kept() {
    let dir = karo_gate_core::ci::fixtures::no_repo("maps-spec-raise");
    karo_gate_core::ci::fixtures::put(
        &dir,
        "pool/hamlets/a/a.json",
        r#"{"kosatsuba": [{"x": 0, "y": 0}], "wells": [{"x": 3, "y": 4}], "meta": {}}"#,
    );
    let r = cli(&words(&["261", "board-well", "a", "b"]), &dir, &dir);
    assert_eq!(
        (r.code, r.stdout.as_str()),
        (1, "a recorded None drawn 5.0\n")
    );
    assert!(r
        .stderr
        .starts_with("measure spec 261 board-well: OSError: "));
    let every = [
        ("238", "inventory-shares"),
        ("242", "inventory-census"),
        ("261", "brook-turn"),
        ("261", "fixtures-and-board"),
        ("261", "row-spread"),
    ];
    for (f, n) in every {
        let r = cli(&words(&[f, n]), &dir, &dir);
        assert!(r.code <= 1);
    }
}
