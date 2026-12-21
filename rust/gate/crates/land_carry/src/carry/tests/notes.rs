// A process reviewer's notes part both sides changed (477 T443): merged by item, each `<!-- item: RN-<n> -->` block with the
// caption line before it, as a set - the shape of `make file-staged`'s stop on `docs/process/reviewer-notes/part-15.md` on
// 2026-12-12 (staging held RN-190 back, the clone appended RN-191 after it; the session's hand merge ebad2a52ac).

use super::super::super::tests::has;
use super::{carried, commit, git, trees};

const PART: &str = "docs/process/reviewer-notes/part-15.md";
const HEAD: &str =
    "# The GM's goal - part 15 of 15\n\nPart 15 of the notes.\n\n## His message (continued)\n\n";

// Item `n`: its caption line, its marker, the GM's words and its context.
fn item(n: u32) -> String {
    format!("Note {n}'s caption (the GM, 2026-12-12):\n\n<!-- item: RN-{n} -->\nThe GM's words: `request.md`, from \"{n}\".\n\nContext: item {n}'s context.\n")
}

// A part holding `items`, a blank line between each.
fn part(items: &[u32]) -> String {
    let blocks: Vec<String> = items.iter().map(|n| item(*n)).collect();
    format!("{HEAD}{}", blocks.join("\n"))
}

#[test]
fn an_item_one_side_removed_beside_one_the_other_appended_is_merged_as_a_set() {
    // RED FIRST (477 T443): before the rule this carry exits 2 - `both sides changed the same words: ``` - the words merge
    // setting the clone's removed RN-190 against the builder's RN-191 appended after it
    let (dir, root, builder) = trees("carry-notes");
    commit(&root, "the base", &[(PART, &part(&[189, 190]))]);
    git(&builder, &["merge", "-q", "--ff-only", "main"]);
    let theirs = part(&[189, 190, 191]);
    commit(
        &builder,
        "T9: built",
        &[(PART, &theirs), ("rust/held.rs", "fn held() {}\n")],
    );
    commit(&root, "RN-190 held back", &[(PART, &part(&[189]))]);
    let (code, out, err) = carried(&root, &builder);
    assert_eq!(code, 0, "{out}{err}");
    has(&out, "carried");
    let text = std::fs::read_to_string(root.join(PART)).unwrap();
    assert_eq!(text, part(&[189, 191]));
    drop(dir);
}

#[test]
fn a_notes_part_is_named_by_its_path_alone() {
    use super::super::notes::is_part;
    assert!(is_part(PART));
    assert!(is_part("docs/process/reviewer-notes/part-1.md"));
    let others = [
        "docs/process/reviewer-notes.md",
        "docs/process/reviewer-notes/part-.md",
        "docs/process/reviewer-notes/part-2a.md",
        "docs/process/reviewer-notes/part-2.txt",
    ];
    assert!(others.iter().all(|p| !is_part(p)));
}

// Item `n` with its context edited, `how`.
fn edited(n: u32, how: &str) -> String {
    item(n).replace("context.", &format!("context, {how}."))
}

// A part under `head` holding `items` whole.
fn whole(head: &str, items: &[String]) -> String {
    format!(
        "{}{}",
        HEAD.replace("of the notes.", head),
        items.join("\n")
    )
}

#[test]
fn items_merge_as_a_set_each_side_s_change_kept() {
    use super::super::notes::merged;
    let i = |ns: &[u32]| ns.iter().map(|n| item(*n)).collect::<Vec<_>>();
    let base = part(&[1, 2, 3]);
    // the clone edits 2, removes 1 and 3 is the builder's to remove, adds 5 and 6; the builder retitles the part, adds 0 first and
    // 4 after 2, removes 3 and adds 6 as the clone did
    let ours = whole(
        "of the notes.",
        &[edited(2, "the clone's"), item(3), item(5), item(6)],
    );
    let theirs = whole("of the notes, retitled.", &i(&[0, 1, 2, 4, 6]));
    let want = whole(
        "of the notes, retitled.",
        &[item(0), edited(2, "the clone's"), item(4), item(5), item(6)],
    );
    assert_eq!(merged(&base, &ours, &theirs).unwrap(), want);
    // a part with no items is its opening; one opening on a marker has none
    assert_eq!(merged("a\n", "a\n", "b\n").unwrap(), "b\n");
    let on_marker = "<!-- item: RN-1 -->\none\n";
    assert_eq!(
        merged(
            on_marker,
            on_marker,
            &format!("{on_marker}\n<!-- item: RN-2 -->\ntwo\n")
        )
        .unwrap(),
        format!("{on_marker}\n<!-- item: RN-2 -->\ntwo\n")
    );
    // a line ending `:` with words just before it is the item before's, as a heading is: the builder's removal of 2 stops on it
    let glued = format!("{HEAD}<!-- item: RN-1 -->\none\nGlued (x):\n\n<!-- item: RN-2 -->\ntwo\n");
    let without = format!("{HEAD}<!-- item: RN-1 -->\none\n");
    assert_eq!(merged(&glued, &glued, &without).unwrap(), without);
    let uno = glued.replace("one", "uno");
    assert_eq!(
        merged(&glued, &uno, &without).unwrap_err(),
        "both sides changed the item RN-1"
    );
}

#[test]
fn a_choice_between_the_sides_stops_naming_it() {
    use super::super::notes::merged;
    let stop = |b: &[String], o: &[String], t: &[String]| {
        merged(
            &whole("of the notes.", b),
            &whole("of the notes.", o),
            &whole("of the notes.", t),
        )
        .unwrap_err()
    };
    let (one, two) = (item(1), item(2));
    let (two_a, two_b) = (edited(2, "a"), edited(2, "b"));
    let base = [one.clone(), two.clone()];
    assert_eq!(
        stop(&base, &[one.clone(), one.clone()], &base),
        "the clone's side holds the item RN-1 twice"
    );
    assert_eq!(
        stop(&base, &base, &[one.clone(), two.clone(), one.clone()]),
        "the builder's side holds the item RN-1 twice"
    );
    assert_eq!(
        stop(&[one.clone(), one.clone()], &base, &base),
        "the carried commit's parent holds the item RN-1 twice"
    );
    assert_eq!(
        stop(&base, &[one.clone(), two_a.clone()], &[one.clone()]),
        "the builder removed the item RN-2, which the clone changed"
    );
    assert_eq!(
        stop(
            &base,
            &[one.clone(), two_a.clone()],
            &[one.clone(), two_b.clone()]
        ),
        "both sides changed the item RN-2"
    );
    assert_eq!(
        stop(
            &[one.clone()],
            &[one.clone(), two_a.clone()],
            &[one.clone(), two_b]
        ),
        "both sides wrote the item RN-2, differently"
    );
    assert_eq!(
        stop(&base, &[one.clone()], &[one.clone(), two_a]),
        "the builder changed the item RN-2, which the clone removed"
    );
    let heads = merged(
        &part(&[1]),
        &whole("A.", &[one.clone()]),
        &whole("B.", &[one]),
    )
    .unwrap_err();
    assert_eq!(heads, "both sides changed the text before the first item");
}

// RED FIRST (501 T26): before the fix each part not ending at one `\n` came back ending at one - part-18.md's trailing blank line
// after RN-223's append (2026-12-21), promotion's check-3483 and check-3484 red on the live walk this test replaces (RN-225: a unit
// test reads no live repo data; the filing asks `holds_itself` of the parts it changes)
#[test]
fn a_part_merged_with_itself_keeps_its_own_ending_byte_for_byte() {
    use super::super::notes::{holds_itself, merged};
    let body = part(&[1, 2]);
    let body = body.trim_end();
    // no ending, one line end, a blank line, two; a heading straight before a marker (part-1.md's RN-003); an opening alone
    let heading = format!("{HEAD}## A run\n<!-- item: RN-3 -->\nWords.\n\n\n");
    for text in [
        body.to_owned(),
        format!("{body}\n"),
        format!("{body}\n\n"),
        format!("{body}\n\n\n"),
        heading,
        "# Only an opening\n\n".to_owned(),
        String::new(),
    ] {
        assert_eq!(merged(&text, &text, &text).unwrap(), text, "{text:?}");
        assert_eq!(holds_itself(&text), Ok(()), "{text:?}");
    }
}

#[test]
fn the_ending_is_the_side_s_that_changed_it_the_clone_s_where_both_did() {
    use super::super::notes::merged;
    let body = part(&[1, 2]);
    let body = body.trim_end();
    let end = |e: &str| format!("{body}{e}");
    // the builder's change of the ending alone, the clone's alone, both's: the clone's
    assert_eq!(
        merged(&end("\n"), &end("\n"), &end("\n\n")).unwrap(),
        end("\n\n")
    );
    assert_eq!(merged(&end("\n"), &end(""), &end("\n")).unwrap(), end(""));
    assert_eq!(
        merged(&end("\n"), &end("\n\n\n"), &end("")).unwrap(),
        end("\n\n\n")
    );
    // the last item removed by one side: the file still ends as it did, not at the blank line before the item gone
    let two = part(&[1, 2]);
    let one = part(&[1]);
    assert_eq!(merged(&two, &one, &two).unwrap(), one);
    assert_eq!(merged(&two, &two, &one).unwrap(), one);
}

#[test]
fn a_part_the_merge_would_change_or_holding_an_id_twice_is_not_itself() {
    use super::super::notes::holds_itself;
    let twice = format!("{}{}", item(1), item(1));
    assert_eq!(
        holds_itself(&twice),
        Err("the carried commit's parent holds the item RN-1 twice".to_owned())
    );
}
