// The one price table: a model's own row, its family's newest for a version not listed, and the base for a family not listed.

use super::{family, price, BASE, BASE_DOLLARS, PRICES};

// Catches a dated name or one with its context size missing its row, and a two-digit version taken for the one its name begins with.
// Asserts GM_ESCALATIONS_FILTERED.complaint_proved.
#[test]
fn a_listed_model_is_priced_by_its_own_row() {
    for (row, dollars) in PRICES {
        for name in [
            row.to_owned(),
            format!("{row}-20261001"),
            format!("{row}[1m]"),
        ] {
            let p = price(&name);
            assert_eq!((p.row, p.dollars, p.own), (row, dollars, true), "{name}");
        }
    }
    assert!(!price("claude-sonnet-5-55").own);
}

// Catches a new release priced as another family's: Sonnet 5.7 at Opus's price is twice too dear.
// Asserts GM_ESCALATIONS_FILTERED.complaint_proved.
// Asserts BUILDER_ACCOUNT_BY_KNOB.spend_from_transcripts.
#[test]
fn an_unlisted_version_takes_its_family_s_newest_row() {
    for (model, row) in [
        ("claude-sonnet-5-7", "claude-sonnet-5-6"),
        ("claude-opus-6-20270301", "claude-opus-5-6"),
        ("claude-fable-6[1m]", "claude-fable-5-2"),
        ("claude-3-5-haiku-20241022", "claude-haiku-5-5"),
        ("sonnet", "claude-sonnet-5-6"),
    ] {
        let p = price(model);
        assert_eq!((p.row, p.own), (row, false), "{model}");
        assert_eq!(p.dollars, price(row).dollars, "{model}");
    }
    for model in ["claude-new-9", ""] {
        let p = price(model);
        assert_eq!((p.row, p.dollars, p.own), (BASE, BASE_DOLLARS, false));
    }
}

// Catches a new row put under an older one of its family, which every unlisted version would then be priced as.
// Asserts GM_ESCALATIONS_FILTERED.complaint_proved.
#[test]
fn each_family_s_newest_row_stands_first() {
    let version = |row: &str| -> Vec<u32> {
        let numbers = row.split('-').skip(2);
        numbers.map(|n| n.parse().unwrap()).collect()
    };
    for (at, (row, _)) in PRICES.iter().enumerate() {
        for (later, _) in &PRICES[at + 1..] {
            let kin = family(row) == family(later);
            assert!(!kin || version(row) > version(later), "{row}, {later}");
        }
    }
}
