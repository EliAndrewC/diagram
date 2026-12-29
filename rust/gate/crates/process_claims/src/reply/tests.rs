// A reply's verdict lines read in each form, their notes in the house style.

use super::parse_reply;

#[test]
fn a_verdict_line_is_read_in_each_form() {
    // Asserts HOUSE_STYLE_CORRECTED.tool_writes_corrected.
    let (v, u) = parse_reply("`VERDICT a::b#c IN-STEP - the colour [§1]`\nVERDICT `d::e#f` - DRIFTED: off\nUNCLAIMED a::b - a choice\nnoise");
    assert_eq!(
        v["a::b#c"],
        ("IN-STEP".to_owned(), "the color [§1]".to_owned())
    );
    assert_eq!(v["d::e#f"].0, "DRIFTED");
    assert_eq!(u, vec![("a::b".to_owned(), "a choice".to_owned())]);
    // the claims index is a JSON record, whose straight quotes the delta check does not hold: a straight-quoted word is corrected
    // too, a curly quotation kept
    let brit = format!("behavio{}", "ur");
    let (v, u) = parse_reply(&format!(
        "VERDICT a::b#c IN-STEP - the \"{brit}\" \u{2013} \u{201c}{brit}\u{201d}\nUNCLAIMED a::b - a \"{brit}\""
    ));
    assert_eq!(
        v["a::b#c"].1,
        format!("the \"behavior\" - \u{201c}{brit}\u{201d}")
    );
    assert_eq!(u[0].1, "a \"behavior\"");
}
