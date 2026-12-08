//! A document split within the bar reads back whole byte for byte, wherever its cuts fall (484 T36).

use std::collections::HashMap;

use super::{head_of, line_spans, part_path, split, stitch, whole, BAR};

/// A document over the bar: an opening, a small section, a section over the budget with level-3 headings, one of them cut at its blank
/// lines (one blank inside a fence, one inside a comment, neither cut), links of every kind.
fn document() -> String {
    let para = |i: usize| {
        format!("Paragraph {i} [usage](usage.md) and [up](../../x.md#a), [web](https://e.org), [here](#walls).\n\n{}\n\n", "w ".repeat(400))
    };
    let mut t = "# Buildings\n\nThe opening, [a link](usage.md).\n\n---\n\n## Scale\n\nSmall.\n\n## Vocabulary\n\n### Walls\n\n".to_owned();
    t.push_str("```\nfenced\n\n## not a heading\n```\n\n<!-- Research: a - CONVENTION\n\nstill a comment -->\n\n");
    for i in 0..30 {
        t.push_str(&para(i));
    }
    t.push_str("### Gates\n\nGates [g](building-programs.md).\n\n## Checklist\n\n");
    // a run of one-line comments with no blank line, over the budget: cut where a line starts free
    t.push_str(
        &"<!-- Research: c - CONVENTION, a claim of some length to fill the line out -->\n"
            .repeat(300),
    );
    for i in 30..40 {
        t.push_str(&para(i));
    }
    t
}

#[test]
fn a_split_document_reads_back_whole_and_each_file_is_within_the_bar() {
    let text = document();
    assert!(text.len() > BAR);
    let files = split(&text, "docs/m/buildings.md", "484 T36");
    assert!(files.len() > 3);
    assert!(files.iter().all(|(_, t)| t.len() <= BAR));
    let (head, parts) = (files[0].1.clone(), &files[1..]);
    assert!(
        head.starts_with("# Buildings\n\nThe opening, [a link](usage.md).\n\n---\n\n## Parts\n")
    );
    assert!(head.contains("- [part-1.md](buildings/part-1.md): Scale; Vocabulary; Walls\n"));
    assert!(head.contains("Walls (continued)"));
    assert_eq!(parts[0].0, "docs/m/buildings/part-1.md");
    let p1 = &parts[0].1;
    assert!(p1.starts_with("# Buildings - part 1 of "));
    assert!(p1.contains(
        "[usage](../usage.md) and [up](../../../x.md#a), [web](https://e.org), [here](#walls)"
    ));
    assert!(p1.contains(
        "fenced\n\n## not a heading\n```\n\n<!-- Research: a - CONVENTION\n\nstill a comment -->"
    ));
    assert!(parts[1]
        .1
        .contains("which lists every part (484 T36); it opens partway through \"Walls\".\n\n"));
    let texts: Vec<String> = parts.iter().map(|p| p.1.clone()).collect();
    assert_eq!(stitch(head.clone(), &texts), text);
    let disk: HashMap<String, String> = files.into_iter().collect();
    let read = |p: &str| Ok::<_, ()>(disk.get(p).cloned());
    assert_eq!(whole(head, "docs/m/buildings.md", read), Ok(text));
}

#[test]
fn a_document_within_the_bar_or_with_no_part_is_itself() {
    assert_eq!(
        split("# A\n\n## B\n", "a.md", "t"),
        [("a.md".to_owned(), "# A\n\n## B\n".to_owned())]
    );
    assert_eq!(
        stitch("# A\n\n## Parts\n".to_owned(), &[]),
        "# A\n\n## Parts\n"
    );
    assert_eq!(
        whole("x".to_owned(), "a.md", |_| Ok::<_, ()>(None)),
        Ok("x".to_owned())
    );
    assert_eq!(
        whole("x".to_owned(), "a.md", |_| Err::<Option<String>, _>(7)),
        Err(7)
    );
    // a head with no opening, and one whose Parts heading is missing, keep what they hold
    let part = "# A - part 1 of 1\n\nPart 1.\n\n## B\n[l](../c.md)\n".to_owned();
    assert_eq!(
        stitch("## Parts\n\n- x\n".to_owned(), &[part.clone()]),
        "## B\n[l](c.md)\n"
    );
    assert_eq!(
        stitch("# A\n".to_owned(), &[part]),
        "# A\n## B\n[l](c.md)\n"
    );
    // a document with no level-2 heading is cut at its blank lines; with no title, its parts are named by its file
    let flat = "x\n\n".repeat(BAR / 2);
    let files = split(&flat, "d/flat.md", "t");
    assert_eq!(files.len(), 3);
    assert!(files[1].1.starts_with("# flat.md - part 1 of 2\n"));
    let titled = format!("# T\n{flat}");
    let files = split(&titled, "d/t.md", "t");
    assert!(files[0].1.starts_with("# T\n## Parts\n"));
    let parts: Vec<String> = files[1..].iter().map(|f| f.1.clone()).collect();
    assert_eq!(stitch(files[0].1.clone(), &parts), titled);
}

#[test]
fn a_part_path_and_its_head() {
    assert_eq!(part_path("docs/a.md", 2), "docs/a/part-2.md");
    assert_eq!(head_of("docs/a/part-12.md").as_deref(), Some("docs/a.md"));
    for p in [
        "docs/a/part-.md",
        "docs/a/part-x.md",
        "docs/a/notes.md",
        "part-1.md",
        "docs/a/part-1.txt",
    ] {
        assert_eq!(head_of(p), None, "{p}");
    }
}

/// Each file's kept lines are the whole's lines its spans name, its others (the parts list, a part's header) none of them (484 T44).
#[test]
fn each_file_s_lines_fall_where_the_whole_holds_them() {
    let text = document();
    let files = split(&text, "docs/m/buildings.md", "484 T36");
    let parts: Vec<String> = files[1..].iter().map(|p| p.1.clone()).collect();
    let whole: Vec<&str> = text.split_inclusive('\n').collect();
    let spans = line_spans(&files[0].1, &parts);
    assert_eq!(spans.len(), files.len());
    assert_eq!(spans[1].0, 5);
    let mut next = 1;
    for ((_, t), &(first, count, at)) in files.iter().zip(&spans) {
        assert_eq!(at, next);
        next += count;
        let own: Vec<&str> = t.split_inclusive('\n').collect();
        for k in 0..count {
            assert_eq!(own[first - 1 + k].replace("](../", "]("), whole[at - 1 + k]);
        }
    }
    assert_eq!(next - 1, whole.len());
    // an unsplit document's lines are all its own
    assert_eq!(line_spans("a\nb\n", &[]), vec![(1, 2, 1)]);
}
