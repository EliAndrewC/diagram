use super::{rows, Row};

// Catches a changed line read by how it opens: `+++` and `---` inside a hunk are text, and the lines after them keep their numbers.
#[test]
fn a_changed_line_that_opens_as_a_header_is_text_inside_its_hunk() {
    let diff = "diff --git a/x b/x\nindex 1..2 100644\n--- a/x\n+++ b/x\n@@ -3,3 +3,4 @@ fn f() {\n---- a/no\n-last\n+++ b/no\n+++\n+end\n kept\n\
                \\ No newline at end of file\n--- a/y z\t\n+++ /dev/null\n@@ -1 +0,0 @@\n---\n";
    let got: Vec<Row> = rows(diff).collect();
    assert_eq!(
        got,
        [
            Row::File("a/x b/x"),
            Row::Other("index 1..2 100644"),
            Row::Old(Some("x")),
            Row::New(Some("x")),
            Row::Hunk {
                old: (3, 3),
                new: (3, 4)
            },
            Row::Removed(3, "--- a/no"),
            Row::Removed(4, "last"),
            Row::Added(3, "++ b/no"),
            Row::Added(4, "++"),
            Row::Added(5, "end"),
            Row::Kept("kept"),
            Row::Other("\\ No newline at end of file"),
            Row::Old(Some("y z")),
            Row::New(None),
            Row::Hunk {
                old: (1, 1),
                new: (0, 0)
            },
            Row::Removed(1, "--"),
        ]
    );
}

// Catches a line outside every hunk taken for a change, and a header of no readable numbers opening a hunk.
#[test]
fn a_line_in_no_hunk_is_no_change() {
    for line in [
        "+x",
        "-x",
        " x",
        "@@ broken @@",
        "@@ -1 @@",
        "@@ -1 +x @@",
        "@@ -1,y +1 @@",
        "@@",
    ] {
        assert_eq!(rows(line).next(), Some(Row::Other(line)), "{line}");
    }
    // a side with no prefix keeps its name
    assert_eq!(rows("+++ x").next(), Some(Row::New(Some("x"))));
}
