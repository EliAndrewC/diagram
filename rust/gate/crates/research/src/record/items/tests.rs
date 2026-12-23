// The item tags (feature 451 T187).

use super::{blocks, faults, items, strip, Item};

fn tag(id: &str, label: &str, guess: &str) -> String {
    format!(
        r#"<span class="item" data-item="{id}" data-label="{label}" data-guess="{guess}"></span>"#
    )
}

const PAGE: &str = r#"<h2 id="x">How our maps draw it</h2>
<ul>
<li><strong>A shrine in every compound.</strong><br>Accurate for every office.TAG1</li>
<li><strong>The tree beside it.</strong><br>That they give it a tree is a GUESS.TAG2</li>
</ul>
<p>One shrine, a deliberate deviation.TAG3</p>"#;

fn page() -> String {
    PAGE.replace("TAG1", &tag("shrine", "ATTESTED", ""))
        .replace(
            "TAG2",
            &tag(
                "tree",
                "GUESS",
                "The tree beside the shrine: no account gives it as the custom",
            ),
        )
        .replace("TAG3", &tag("one", "DEVIATION", ""))
}

#[test]
fn a_page_s_tags_read_with_their_blocks() {
    let got = items(&page());
    assert_eq!(got.len(), 3);
    assert_eq!(
        got[1],
        Item {
            id: "tree".into(),
            label: "GUESS".into(),
            guess: "The tree beside the shrine: no account gives it as the custom".into(),
            block: "The tree beside it. That they give it a tree is a GUESS.".into(),
        }
    );
    assert_eq!(got[2].block, "One shrine, a deliberate deviation.");
    let f = faults("p.html", &page());
    assert_eq!(f, Vec::<String>::new());
}

#[test]
fn an_entity_in_a_bullet_is_decoded_and_a_tag_outside_a_block_reads_the_page() {
    let html = format!("lead {} a GUESS", tag("x", "GUESS", "it&#x27;s ours"));
    let got = items(&html);
    assert_eq!(got[0].guess, "it's ours");
    assert_eq!(got[0].block, "lead a GUESS");
}

#[test]
fn a_tag_whose_block_says_another_label_is_refused() {
    let relabeled = page().replace(
        r#"data-item="tree" data-label="GUESS""#,
        r#"data-item="tree" data-label="ATTESTED""#,
    );
    let f = faults("p.html", &relabeled);
    assert_eq!(f.len(), 1, "{f:?}");
    let said = &f[0];
    assert!(said.contains("item `tree` - its tag says ATTESTED"),);
    let conv = format!("<li>A rule of ours.{}</li>", tag("c", "CONVENTION", ""));
    assert!(faults("p.html", &conv)[0].contains("says CONVENTION"));
    let conv_ok = format!(
        "<li>A convention of the drawing.{}</li>",
        tag("c", "CONVENTION", "")
    );
    assert!(faults("p.html", &conv_ok).is_empty());
    // a block holding a guess and a deviation tags each (451 T192: 27 such blocks on 22 drawing pages, measured 2026-11-23 by
    // `.git/t192/tag.py`'s label words); the deviation's own word is what its tag needs
    let dev = format!(
        "<li>Ours, a GUESS and a deviation.{}{}</li>",
        tag("d", "DEVIATION", ""),
        tag("g", "GUESS", "That it is ours: no page says")
    );
    assert!(faults("p.html", &dev).is_empty());
    let no_word = format!("<li>Ours, a GUESS.{}</li>", tag("d", "DEVIATION", ""));
    assert!(faults("p.html", &no_word)[0].contains("says DEVIATION"));
}

#[test]
fn a_bad_id_a_twice_tagged_id_and_an_unknown_label_are_refused() {
    let html = format!(
        "<li>a GUESS{}</li><li>a GUESS{}</li><li>a GUESS{}</li><li>x{}</li>",
        tag("Bad Id", "GUESS", "b"),
        tag("dup", "GUESS", "b"),
        tag("dup", "GUESS", "b"),
        tag("odd", "MAYBE", ""),
    );
    let f = faults("p.html", &html);
    assert_eq!(f.len(), 3, "{f:?}");
    assert!(f[0].contains("lowercase slug"));
    assert!(f[1].contains("tagged twice"));
    assert!(f[2].contains("`MAYBE` is not one of"));
}

// A GUESS tag's bullet is owed only where a pop-up references the item (451 T192, the GM's cheap route 2026-11-24): an unreferenced
// tag names its item and label alone, and the registry refuses a reference to a tag with no `data-guess`.
#[test]
fn a_guess_tag_with_no_bullet_is_no_fault_on_its_page() {
    let html = format!(
        "<li>a GUESS{}</li><li>a GUESS{}</li>",
        tag("bare", "GUESS", " "),
        r#"<span class="item" data-item="none" data-label="GUESS"></span>"#
    );
    assert_eq!(faults("p.html", &html), Vec::<String>::new());
}

// Tagging moves nothing a pop-up's fingerprint reads (feature 451 T192): `strip` takes every well-formed tag out and leaves a malformed
// one, which then stays visible.
#[test]
fn strip_takes_out_each_well_formed_tag_and_leaves_a_malformed_one() {
    let bare = "<li><strong>A gate.</strong> Guarded, a GUESS.</li>";
    let tagged = bare.replace(
        "</li>",
        &format!(
            "{}</li>",
            tag("gate", "GUESS", "That it is guarded: no page says")
        ),
    );
    assert_ne!(tagged, bare);
    assert_eq!(strip(&tagged), bare);
    let malformed = r#"<li>x<span class="item" data-item="g">y</span></li>"#;
    assert_eq!(strip(malformed), malformed);
}

#[test]
fn an_unresearched_tag_is_a_fifth_label_its_block_saying_so() {
    // feature 451 T236 (the GM 2026-11-25): UNRESEARCHED, not yet searched, beside a GUESS, searched and silent
    let html = format!(
        "<li>The fence's height is UNRESEARCHED: no search has run.{}</li>",
        tag("fence", "UNRESEARCHED", "")
    );
    assert_eq!(faults("p.html", &html), Vec::<String>::new());
    assert_eq!(items(&html)[0].label, "UNRESEARCHED");
    // a block that does not say it is refused, as a GUESS's is
    let silent = html.replace("UNRESEARCHED: no", "four feet: no");
    let f = faults("p.html", &silent);
    assert_eq!(f.len(), 1, "{f:?}");
    assert!(f[0].contains("its tag says UNRESEARCHED"), "{f:?}");
    // an ATTESTED block that calls itself unresearched says another label
    let attested = html.replace(r#"data-label="UNRESEARCHED""#, r#"data-label="ATTESTED""#);
    assert_eq!(faults("p.html", &attested).len(), 1);
}

// A page's blocks read as an item's own block is read (451 T226): the tagged block's words are among the untagged page's.
#[test]
fn every_block_is_read_as_an_item_s_block() {
    let bare =
        "<ul>\n<li><strong>Why?</strong><br>Drawn so, a GUESS.</li>\n</ul>\n<p>Another.</p>\n";
    let tagged = bare.replace("a GUESS.", &format!("a GUESS.{}", tag("why", "GUESS", "")));
    let standing = blocks(bare);
    assert_eq!(standing.len(), 2);
    assert!(items(&tagged).iter().all(|i| standing.contains(&i.block)));
}

// A comment inside a tag is read as part of the token; a tag the reader still cannot read is a fault naming the form (451 T226).
#[test]
fn a_comment_inside_a_tag_is_read_and_an_unreadable_tag_is_a_fault() {
    let page = "<p>Past the corner, UNRESEARCHED.<span class=\"item\" data-item=\"corner\" data-label=\"UNRESEARCHED\" data-guess=\"g\"><!-- 449 T432 --></span></p>\n";
    assert_eq!(items(page).len(), 1);
    assert_eq!(strip(page), "<p>Past the corner, UNRESEARCHED.</p>\n");
    assert!(faults("p.html", page).is_empty());
    let broken =
        "<p>A GUESS.<span class=\"item\" data-item=\"x\" data-label=\"GUESS\">words</span></p>\n";
    let found = faults("p.html", broken);
    assert_eq!(found.len(), 1);
    assert!(found[0].starts_with("p.html: 1 item tag(s) the tag reader cannot read"));
}

// A tag's block opens at the last `<li>` or `<p>` closed before it, as a search back from the tag found it: an opening the tag itself
// stands in is none, and a tag before every block reads from the page's top (502 T88: the page's openings are read once).
#[test]
fn a_tag_s_block_opens_at_the_last_opening_closed_before_it() {
    let t = |id: &str| tag(id, "ATTESTED", "");
    let html = format!(
        "top {}</p><ul><li>one<p class=\"x\">two {}</p> three {}</li><li>four</li></ul><p {}>five</p>",
        t("a"),
        t("b"),
        t("c"),
        t("d")
    );
    let blocks: Vec<String> = items(&html).into_iter().map(|i| i.block).collect();
    assert_eq!(blocks[..3], ["top", "two", "two three"]);
    assert!(blocks[3].starts_with("four"), "{blocks:?}");
}

// A comment ends at its first `-->`, whatever dashes it holds; what follows it inside the tag makes the tag unreadable.
#[test]
fn a_comment_in_a_tag_ends_at_its_first_close() {
    let with = |inside: &str| tag("t", "GUESS", "g").replace("></", &format!(">{inside}</"));
    for read in [
        "<!---->",
        "<!-- a - b -- c -->",
        "<!-- a --->",
        "<!--> a -->",
        "<!-- a\nb --> <!-- c -->",
    ] {
        assert_eq!(items(&with(read)).len(), 1, "{read}");
    }
    for unread in ["<!-- a --> b <!-- c -->", "<!-->", "<!-- a --", "<!-- a ->"] {
        assert_eq!(items(&with(unread)).len(), 0, "{unread}");
    }
}
