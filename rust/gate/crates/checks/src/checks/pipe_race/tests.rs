// The pipe form is red on the forced race and refused; the here-string form is green and passes.

use std::process::Command;

use super::super::tests::{commit, put, repo};
use super::{cli, scan};

// The forced interleaving: the matching line, then more text than a pipe and grep's own buffer hold together, so the writer is always
// still writing when grep exits at its match. The text is one long line, which bash builds and splits in no time.
const PRELUDE: &str = "set -uo pipefail\nseen() { local __seen_var=$1; shift; grep \"$@\" <<< \"${!__seen_var}\"; }\nprintf -v PAD '%262144s' x\nbig() { printf 'MATCH\\n%s\\n' \"$PAD\"; }\nLONG=$(big)\nset -- MATCH \"$PAD\"\n";

// Each form's check line, as a suite or a script writes it, and whether it is the pipe form.
const FORMS: [(&str, bool); 8] = [
    ("printf '%s' \"$LONG\" | grep -q MATCH", true),
    ("echo \"$LONG\" | grep -q MATCH", true),
    ("printf '%s\\n' \"$@\" | grep -qx MATCH", true),
    ("big | grep -q MATCH", true),
    ("big | grep -m1 MATCH >/dev/null", true),
    ("seen LONG -q MATCH", false),
    ("o=$(big) && seen o -q MATCH", false),
    ("grep -qx MATCH <<< \"$(printf '%s\\n' \"$@\")\"", false),
];

// Which of the lines, run one after another under the forced race by one `bash`, find the line that is there.
fn found(lines: &[&str]) -> Vec<usize> {
    let mut script = PRELUDE.to_owned();
    for (i, line) in lines.iter().enumerate() {
        script += &format!("{line} && echo FOUND {i}\n");
    }
    let out = Command::new("bash").arg("-c").arg(script).output().unwrap();
    let said = String::from_utf8_lossy(&out.stdout).into_owned();
    said.lines()
        .filter_map(|l| l.strip_prefix("FOUND ")?.parse().ok())
        .collect()
}

#[test]
fn each_pipe_form_reads_a_present_line_absent_and_is_refused_its_here_string_finds_it() {
    // negated, the pipe form is a false pass on a line that is there
    let negated = "! printf '%s' \"$LONG\" | grep -q MATCH";
    let mut lines: Vec<&str> = FORMS.iter().map(|f| f.0).collect();
    lines.push(negated);
    let here = (0..FORMS.len()).filter(|i| !FORMS[*i].1);
    let wanted: Vec<usize> = here.chain([FORMS.len()]).collect();
    assert_eq!(found(&lines), wanted);
    for (line, pipe) in FORMS {
        assert_eq!(scan(line).len(), usize::from(pipe), "{line}");
    }
    assert_eq!(scan(negated).len(), 1);
}

#[test]
fn what_the_scan_reads_and_leaves() {
    // grep's words that read to the end, an or-list, a comment, a here-string
    for line in [
        "printf '%s' \"$OUT\" | grep -c x",
        "printf '%s' \"$OUT\" | grep -E 'a|b' -o",
        "a || grep -q x f",
        "  # printf '%s' \"$OUT\" | grep -q x",
        "grep -q x <<< \"$OUT\"",
        "x | head -1",
        "x | grep --line-buffered y",
    ] {
        assert!(scan(line).is_empty(), "{line}");
    }
    for line in [
        "x | grep -Eq y",
        "x | grep -E -q y",
        "x|grep -l y",
        "x | grep --quiet y",
        "x | grep --max-count=1 y",
    ] {
        assert_eq!(scan(line).len(), 1, "{line}");
    }
    // a pipe continued onto the next line is read there, named at its first line
    assert_eq!(
        scan("a\nx |\n  grep -q y\nb\n"),
        vec![(2, "x | grep -q y".to_owned())]
    );
    assert_eq!(scan("x | \\\n  grep -q y\n").len(), 1);
    // the escape takes two words and eight characters
    assert!(scan("run 'ps | grep -q make' # pipe-ok: a guard's payload").is_empty());
    assert_eq!(scan("run 'ps | grep -q make' # pipe-ok: payload").len(), 1);
    assert_eq!(scan("run 'ps | grep -q make' # pipe-ok: a b").len(), 1);
}

#[test]
fn the_check_names_each_line_in_the_scope_and_passes_a_clean_tree() {
    let dir = repo("pipe-race");
    put(
        &dir,
        "tests/hooks/test-a.sh",
        "set -uo pipefail\nprintf '%s' \"$OUT\" | grep -q x && ok\n",
    );
    put(&dir, "scripts/run", "#!/usr/bin/env bash\nx | grep -q y\n");
    put(&dir, "scripts/notes.txt", "x | grep -q y\n");
    put(&dir, "scripts/data", "plain\nx | grep -q y\n");
    put(&dir, "rust/x.sh", "x | grep -q y\n");
    commit(&dir);
    let root = dir.to_string_lossy().into_owned();
    let said = cli(
        &["--root".to_owned(), root.clone()],
        std::path::Path::new("/"),
    );
    assert_eq!(said.code, 1);
    assert!(
        said.stderr
            .contains("pipe-race: scripts/run:2: x | grep -q y\n"),
        "{}",
        said.stderr
    );
    assert!(
        said.stderr
            .contains("pipe-race: tests/hooks/test-a.sh:2: printf"),
        "{}",
        said.stderr
    );
    assert!(
        said.stderr.contains("pipe-race: 2 line(s)"),
        "{}",
        said.stderr
    );
    assert!(
        !said.stderr.contains("notes.txt")
            && !said.stderr.contains("data")
            && !said.stderr.contains("rust/")
    );
    put(&dir, "tests/hooks/test-a.sh", "seen OUT -q x && ok\n");
    put(
        &dir,
        "scripts/run",
        "#!/usr/bin/env bash\ngrep -q y <<< \"$(x)\"\n",
    );
    let said = cli(&[], &dir);
    assert_eq!(said.code, 0, "{}", said.stderr);
    assert!(said.stdout.starts_with("pipe-race: no shell file"));
}
