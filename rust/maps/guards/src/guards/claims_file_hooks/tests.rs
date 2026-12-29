// The decider on the suite's shapes; `tests/hooks/test-claims-file-hooks.sh` drives the hook itself.

use serde_json::{json, Value};

use super::{decide, hit};
use karo_hooks::protocol::{Answer, Event};
use karo_os::session::Session;

const F: &str = "research/RESEARCH-CLAIMS.md";

fn event(tool: &str, input: &Value) -> Event {
    Event {
        name: "PreToolUse".to_owned(),
        input: json!({"tool_name": tool, "tool_input": input}),
    }
}

fn bash(cmd: &str) -> Option<String> {
    hit(&event("Bash", &json!({"command": cmd})))
}

// Asserts LARGE_FILE_EDITED_BY_TOOL.sheet_hand_refused.
#[test]
fn a_file_tool_on_the_sheet_is_a_hit() {
    assert_eq!(
        hit(&event("Read", &json!({"file_path": F}))).as_deref(),
        Some("Read")
    );
    assert_eq!(
        hit(&event("NotebookEdit", &json!({"notebook_path": F}))).as_deref(),
        Some("NotebookEdit")
    );
    assert_eq!(hit(&event("Edit", &json!({"file_path": "other.md"}))), None);
    assert_eq!(
        hit(&Event {
            name: "PreToolUse".to_owned(),
            input: json!({"tool_name": "Read"})
        }),
        None
    );
    assert_eq!(
        hit(&event("Grep", &json!({"command": format!("cat {F}")}))),
        None
    );
}

// Asserts LARGE_FILE_EDITED_BY_TOOL.sheet_hand_refused.
// Asserts LARGE_FILE_EDITED_BY_TOOL.mention_passes.
#[test]
fn a_bash_command_that_touches_the_file_is_a_hit_and_a_mention_is_not() {
    assert_eq!(bash(&format!("cat {F}")).as_deref(), Some("Bash"));
    assert_eq!(bash(&format!("echo x >> {F}")).as_deref(), Some("Bash"));
    assert_eq!(
        bash(&format!("make lines FILE={F}")).as_deref(),
        Some("Bash")
    );
    assert_eq!(bash(&format!("ls; grep -n x {F}")).as_deref(), Some("Bash"));
    assert_eq!(bash(&format!("git add {F}")), None);
    assert_eq!(bash("grep -rn RESEARCH-CLAIMS.md docs"), None);
    assert_eq!(bash("grep -c"), None);
    assert_eq!(bash("make research-claims Q=1"), None);
    assert_eq!(
        bash("make research-claims-move TO=/diagram/.worktrees"),
        None
    );
    assert_eq!(bash("echo RESEARCH-CLAIMS"), None);
}

// Asserts LARGE_FILE_EDITED_BY_TOOL.sheet_hand_refused.
// Asserts LARGE_FILE_EDITED_BY_TOOL.mention_passes.
#[test]
fn the_refusal_names_the_tools_and_nothing_else_is_read() {
    karo_os::log::quiet();
    let e = event("Read", &json!({"file_path": F}));
    let got = decide(&e, &Session::from_input(&e.input));
    assert!(
        matches!(&got[..], [Answer::Refuse(t)] if t.contains("not opened by hand (Read)") && t.contains("make research-claim Q=") && t.contains("make research-claims-move TO=<dir>"))
    );
    let other = event("Read", &json!({"file_path": "x"}));
    assert!(decide(&other, &Session::from_input(&other.input)).is_empty());
    let mention = event("Bash", &json!({"command": "echo RESEARCH-CLAIMS"}));
    assert!(decide(&mention, &Session::from_input(&mention.input)).is_empty());
}

// A git command is no touch of the sheet however git is spelled, as the bare `git` is not.
// Asserts LARGE_FILE_EDITED_BY_TOOL.mention_passes.
#[test]
fn git_is_read_however_it_is_spelled() {
    for s in ["", "\\", "/usr/bin/", "command ", "env -i "] {
        assert_eq!(bash(&format!("{s}git mv {F} x.md")), None, "{s}");
        assert_eq!(bash(&format!("ls; {s}git rm {F}")), None, "{s}");
    }
    assert_eq!(bash(&format!("legit mv {F} x.md")).as_deref(), Some("Bash"));
}

// `make lines` or `make append` touches the sheet only as a call (`karo_base::make::invoked`), not where a script quotes one.
// Asserts LARGE_FILE_EDITED_BY_TOOL.mention_passes.
#[test]
fn a_quoted_make_lines_is_no_touch() {
    let script = "cd x && python3 - <<'EOF'\np='Makefile'\ns=open(p).read()\nold='e.g. make lines FILE=/diagram/.clones/RESEARCH-CLAIMS.md KEY=\"^- 269\"'\nassert old in s\nEOF\nmake lines 2>&1 | head -2";
    assert_eq!(bash(script), None);
    assert_eq!(bash(&format!("echo 'make append FILE={F}'")), None);
    assert_eq!(
        bash(&format!("timeout 60 make -s lines FILE={F}")).as_deref(),
        Some("Bash")
    );
    assert_eq!(
        bash(&format!("make append FILE={F} LINE=x")).as_deref(),
        Some("Bash")
    );
}

// A quoted argument of several words is a mention, never a touch, such as a `make task-add` TITLE naming the sheet's file and the word
// cp; a quoted lone path, and a `-c` script, are still read.
// Asserts LARGE_FILE_EDITED_BY_TOOL.mention_passes.
#[test]
fn a_quoted_title_naming_the_sheet_is_a_mention() {
    let title =
        format!("make task-add F=463 TITLE=\"the guard refused a cp of {F} by hand, paths: x\"");
    assert_eq!(bash(&title), None);
    assert_eq!(bash(&format!("make task-add F=1 TITLE='cp to {F}'")), None);
    assert_eq!(bash(&format!("cat \"{F}\"")).as_deref(), Some("Bash"));
    assert_eq!(bash(&format!("cp x '{F}'")).as_deref(), Some("Bash"));
    assert_eq!(
        bash(&format!("python3 -c \"print(open('{F}').read())\"")).as_deref(),
        Some("Bash")
    );
    assert_eq!(bash(&format!("bash -c 'cat {F}'")).as_deref(), Some("Bash"));
    assert_eq!(
        bash(&format!("echo \"a title\" && cp x {F}")).as_deref(),
        Some("Bash")
    );
}

// A multi-word quoted program is a script, never a mention, judged by the pipeline segment the quote stands in (after the last `|`,
// `(` or backtick), not by the piece's first word; a double quote holding `$(` or a backtick runs a command.
// Asserts LARGE_FILE_EDITED_BY_TOOL.sheet_hand_refused.
// Asserts LARGE_FILE_EDITED_BY_TOOL.mention_passes.
#[test]
fn a_quoted_script_is_a_touch_wherever_it_stands() {
    let touch = |cmd: String| assert_eq!(bash(&cmd).as_deref(), Some("Bash"), "{cmd}");
    touch(format!("awk 'BEGIN{{print \"x\" > \"{F}\"}}'"));
    touch(format!("perl -e 'open my $f, \">>\", \"{F}\"'"));
    touch(format!("bash -lc \"cat {F}\""));
    touch(format!("echo x | awk 'BEGIN{{print \"x\" > \"{F}\"}}'"));
    touch(format!(
        "find . -exec awk 'BEGIN{{print \"x\" > \"{F}\"}}' \\;"
    ));
    touch(format!("echo \"$(cat {F})\""));
    touch(format!("echo \"`cat {F}`\""));
    touch(format!("eval \"cat {F}\""));
    touch(format!("ls | xargs sed -i 's/a b/c/' {F}"));
    assert_eq!(bash(&format!("make task-add F=1 --desc 'cat {F}'")), None);
    let piped = format!("echo x | make task-add F=1 TITLE=\"awk wrote {F} | cp\"");
    assert_eq!(bash(&piped), None);
    let after = format!("make task-add F=1 TITLE=\"x | awk\" MSG='cp to {F}'");
    assert_eq!(bash(&after), None);
}

// `cmd` with each word `S` written as the sheet's path.
fn on_sheet(cmd: &str) -> String {
    karo_text::regex::build(r"\bS\b")
        .expect("the pattern")
        .replace_all(cmd, F)
        .into_owned()
}

fn refused(cmd: &str) {
    let cmd = on_sheet(cmd);
    assert_eq!(bash(&cmd).as_deref(), Some("Bash"), "{cmd}");
}

fn passes(cmd: &str) {
    let cmd = on_sheet(cmd);
    assert_eq!(bash(&cmd), None, "{cmd}");
}

// The programs the guard's old list of readers and writers left out (523 T77), one no list would hold, and each redirect.
// Asserts LARGE_FILE_EDITED_BY_TOOL.sheet_hand_refused.
#[test]
fn any_program_given_the_sheet_opens_it() {
    for c in [
        "cut -d'|' -f1 S",
        "sort S",
        "sort -o S x",
        "tac S",
        "dd if=x of=S",
        "ln -sf x S",
        "some-new-tool S",
        "sudo -u x tac S",
        "echo x >S",
        "echo x &> \"S\"",
        "ls >| S",
        "(ls; ls x) > S",
        "wc -l < S",
        "git log > S",
        "if true; then tac S; fi",
        "python3 tool.py S",
        "bash tool.sh S",
    ] {
        refused(c);
    }
}

// A command in a command, and a name that holds the sheet, are read as the command they run.
// Asserts LARGE_FILE_EDITED_BY_TOOL.sheet_hand_refused.
#[test]
fn the_sheet_is_followed_into_what_runs() {
    for c in [
        "bash -c \"bash -c 'tac S'\"",
        "bash <<'EOF'\ntac S\nEOF",
        "flock /tmp/l -c 'tac S'",
        "find S -delete",
        "find . -name RESEARCH-CLAIMS.md -exec tac {} \\;",
        "find . -exec tac S \\;",
        "echo S | xargs tac",
        "X=S; tac $X",
        "export X=S && cut -f1 \"${X}\"",
        "X=S; echo y > $X",
        "for f in a S; do tac \"$f\"; done",
        "make task-add TITLE=\"x `tac S`\"",
        "make task-add TITLE=\"x $(tac S)\"",
    ] {
        refused(c);
    }
    for c in [
        "bash <<'EOF'\necho S\nEOF",
        "find . -name RESEARCH-CLAIMS.md",
        "find . -exec ls S \\;",
        "find . -name x -delete",
        "echo S | xargs ls",
        "echo S | tac",
        "X=S; echo $X; tac $XY",
        "X=S; tac other.md",
        "for f in a b; do echo S; done",
    ] {
        passes(c);
    }
    // an unclosed quote is no command bash runs: its words are read apart, the safe side
    refused("tac \"never closed S");
}

// Asserts LARGE_FILE_EDITED_BY_TOOL.mention_passes.
#[test]
fn a_listing_with_a_redirect_elsewhere_is_a_mention() {
    for c in [
        "ls -la S 2>&1",
        "ls -la S 2>&1 | head -20; ls /x 2>&1",
        "ls S > /tmp/out.txt",
        "ls S 2>/dev/null",
        "stat S >/dev/null 2>&1",
        "test -f S && echo yes",
        "cat x <<< S",
        "tac x # not S",
        "make lines FILE=handoff.md KEY=S",
        "make task-add TITLE=S >/tmp/o",
        "cat > /tmp/note.md <<'EOF'\nnever cat S > x\nEOF",
    ] {
        passes(c);
    }
}

// Asserts LARGE_FILE_EDITED_BY_TOOL.sheet_hand_refused.
// Asserts LARGE_FILE_EDITED_BY_TOOL.mention_passes.
#[test]
fn a_searchs_pattern_is_told_from_its_files() {
    for c in [
        "grep -A 3 x S",
        "grep -e x S",
        "grep --regexp=x S",
        "grep -f S docs",
        "grep -rn x --include=RESEARCH-CLAIMS.md .",
        "rg RESEARCH-CLAIMS.md S",
    ] {
        refused(c);
    }
    for c in [
        "grep -A 3 S docs",
        "grep -rn -e S docs",
        "grep --regexp=S docs",
        "grep -rn x --exclude=RESEARCH-CLAIMS.md .",
    ] {
        passes(c);
    }
}

// Asserts LARGE_FILE_EDITED_BY_TOOL.sheet_hand_refused.
// Asserts LARGE_FILE_EDITED_BY_TOOL.mention_passes.
#[test]
fn a_sed_or_awk_script_opens_only_what_it_reads_or_writes() {
    for c in [
        "sed -n 5p S",
        "sed -e 's/a/b/' S",
        "sed -n 'w S' x",
        "sed 's/a/b/w S' x",
        "sed '$r S' x",
        "awk '{print $1}' S",
        "awk -f S x",
        "awk 'BEGIN{while((getline l < \"S\")>0) print l}'",
        "awk -v f=S 'BEGIN{print > f}'",
    ] {
        refused(c);
    }
    for c in [
        "sed -i 's#/x/RESEARCH-CLAIMS.md#/y/RESEARCH-CLAIMS.md#' tests/a.sh",
        "sed -i -e 's|a|see S|' x",
        "sed -i 's|a|or S|' x",
        "awk '/RESEARCH-CLAIMS.md/' docs/a.md",
        "awk '$1 > 2 {print \"S\"}' docs/a.md",
    ] {
        passes(c);
    }
}

// Asserts LARGE_FILE_EDITED_BY_TOOL.sheet_hand_refused.
#[test]
fn a_script_that_opens_the_sheet_is_a_touch() {
    for c in [
        "python3 - <<'EOF'\nprint(open('S').read())\nEOF",
        "python3 - <<'EOF'\nfrom pathlib import Path\np = Path('S')\np.write_text('x')\nEOF",
        "python3 - <<'EOF'\np = 'S'\ns = open(p).read()\nEOF",
        "python3 - <<'EOF'\nfor p in ['a', 'S']:\n    open(p, 'w')\nEOF",
        "python3 -c \"import os; os.system('tac S')\"",
        "python3 -c \"import shutil; shutil.copy('S', 'x')\"",
        "perl -pi -e 's/a/b/' S",
        "perl -e 'open(F, \">>S\"); print F 1'",
        "perl -e 'open(F, \"tac S |\")'",
        "node -e 'fs.readFileSync(\"S\")'",
    ] {
        refused(c);
    }
}

// Asserts LARGE_FILE_EDITED_BY_TOOL.mention_passes.
#[test]
fn a_script_editing_another_file_only_names_the_sheet() {
    for c in [
        "python3 - <<'EOF'\np = 'a.rs'\ns = open(p).read()\ns = s.replace('RESEARCH-CLAIMS.md', 'S')\nopen(p, 'w').write(s)\nEOF",
        "python3 - <<'EOF'\nold = 'S'\nnew = 'x'\ns = open('a.rs').read()\nassert old in s\nbold = 1\nopen('a.rs', 'w').write(s.replace(old, new))\nEOF",
        "python3 - <<'EOF'\n# cat S > x\ns = open('a.sh').read()\ns += \"\"\"for c in \"cat S\"; do\n\"\"\"\nopen('a.sh', 'w').write(s)\nEOF",
        "python3 -c \"print('S' in open('a.md').read())\"",
        "python3 -c \"import os; os.system('ls S')\"",
        "perl -0pi -e 's#/x/RESEARCH-CLAIMS\\.md#S#g' a.rs",
        "perl -ne 'print if $_ eq \"S\"' a.rs",
    ] {
        passes(c);
    }
}

// Catches names of the sheet's path, each holding the others, growing without end (S1833).
// Asserts LARGE_FILE_EDITED_BY_TOOL.sheet_hand_refused.
#[test]
fn the_sheets_names_are_put_in_within_bounds() {
    let doubled = "p=$p$p${p}/S; ".repeat(60);
    refused(&format!("{doubled}q=S; tac $p $q"));
}

// Catches `'it'\''s ...'` read unlike the shell, so that a `>` inside the word is taken for a redirect onto the sheet.
// Asserts LARGE_FILE_EDITED_BY_TOOL.mention_passes.
#[test]
fn a_redirect_inside_a_word_with_a_quote_in_it_is_no_write() {
    assert_eq!(bash(r"echo 'it'\''s > research/RESEARCH-CLAIMS.md'"), None);
}
