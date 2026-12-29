// The decider on the suite's shapes; `tests/hooks/test-download-copy-hooks.sh` drives the hook itself.

use serde_json::{json, Value};

use super::{decide, hit};
use karo_hooks::protocol::{Answer, Event};
use karo_os::session::Session;

const F: &str = "/host-l7r-repo/academic-sources/TO-DOWNLOAD.md";

fn event(tool: &str, input: &Value) -> Event {
    karo_os::log::quiet();
    Event {
        name: "PreToolUse".to_owned(),
        input: json!({"tool_name": tool, "tool_input": input}),
    }
}

fn bash(cmd: &str) -> Option<String> {
    hit(&event("Bash", &json!({"command": cmd})))
}

// Asserts DOWNLOAD_COPY_MARKED_BY_GM.sync_alone_writes.
#[test]
fn a_write_of_the_copy_is_a_hit_and_a_read_is_not() {
    assert_eq!(
        hit(&event("Edit", &json!({"file_path": F}))).as_deref(),
        Some(F)
    );
    assert_eq!(
        hit(&event(
            "Edit",
            &json!({"file_path": "research/to-download.md"})
        )),
        None
    );
    assert!(bash(&format!("echo x >> {F}")).is_some());
    assert!(bash(&format!("cp -f a {F}")).is_some());
    assert!(bash(&format!("Path('{F}').write_text(y)")).is_some());
    assert!(bash(&format!("open('{F}', 'a')")).is_some());
    assert_eq!(bash(&format!("cat {F}")), None);
    assert_eq!(bash(&format!("open('{F}', 'r')")), None);
    assert_eq!(
        hit(&Event {
            name: "PreToolUse".to_owned(),
            input: json!({})
        }),
        None
    );
}

// Each shell form that would change, empty, replace or take away the copy.
// Asserts DOWNLOAD_COPY_MARKED_BY_GM.sync_alone_writes.
#[test]
fn every_shell_form_that_writes_the_copy_is_a_hit() {
    let d = "/host-l7r-repo/academic-sources";
    for cmd in [
        format!("truncate -s 0 {F}"),
        format!("dd if=/tmp/a of={F}"),
        format!("sed -E -i 's/a/b/' {F}"),
        format!("sed -Ei 's/a b/c/' {F}"),
        format!("sed -n -i.bak p {F}"),
        format!("perl -pi -e 's/a/b/' {F}"),
        format!("cat a >| {F}"),
        format!("rm -f {F}"),
        format!("rsync -a /tmp/a {F}"),
        format!("cp /tmp/a {F} && echo done"),
        format!("cp /tmp/a /tmp/TO-DOWNLOAD.md {d}/"),
        format!("rsync -a '/tmp/TO-DOWNLOAD.md' {d}/"),
        format!("mv /tmp/TO-DOWNLOAD.md {d}"),
        format!("mv {F} /tmp/"),
        format!("cd {d} && echo x > TO-DOWNLOAD.md"),
        format!("cd {d}; sed -i s/a/b/ ./TO-DOWNLOAD.md"),
        format!("C={F}; echo x >> \"$C\""),
        "git -C /host-l7r-repo checkout -- academic-sources/TO-DOWNLOAD.md".to_owned(),
        format!("rm -rf {d}"),
        format!("mv {d} /tmp/old"),
        // a script the command hands a shell
        format!("bash -c 'truncate -s0 {F}'"),
        format!("cd {d} && timeout 5 bash -ec \"sed -E -i 's/a/b/' TO-DOWNLOAD.md\""),
        format!("sudo /bin/sh -c 'rm {F}' > /tmp/log"),
        format!("bash -c \"sh -c \\\"rm {F}\\\"\""),
        format!("eval 'rm {F}'"),
        format!("bash -s <<'EOF' > /tmp/log\ncd {d}\nperl -pi -e s/a/b/ TO-DOWNLOAD.md\nEOF"),
        // its script's arguments, by their numbers
        format!("bash -c 'rm \"$1\"' _ {F}"),
        format!("sh -c 'truncate -s 0 $0' {F}"),
        format!("bash -c 'for f in \"$@\"; do rm \"$f\"; done' _ /tmp/a '{F}'"),
        format!("bash -s -- {F} <<'EOF'\nrm \"${{1}}\"\nEOF"),
        // a script piped to it, or on its here-string
        format!("echo 'rm {F}' | bash"),
        format!("echo -e \"cd {d}\\nrm TO-DOWNLOAD.md\" | sudo sh -s"),
        format!("printf '%s\\n' 'cd {d}' 'rm TO-DOWNLOAD.md' | bash"),
        format!("printf 'rm %s' {F} | sh"),
        format!("printf 'rm {F}' extra | sh"),
        format!("cat <<'EOF' | bash\ntruncate -s 0 {F}\nEOF"),
        format!("cat <<EOF | bash -s {F}\nrm $1\nEOF"),
        // a delimiter is any word, its body read past a line that only begins as it does
        format!("bash <<'END-MSG'\nEND\nrm {F}\nEND-MSG"),
        format!("bash <<EOF.1\nEOF\nrm {F}\nEOF.1"),
        format!("bash -s {F} <<EOF\n:\n  EOF\nrm $1\nEOF"),
        format!("cat <<-EOF | bash -s {F}\n:\n  EOF\nrm $1\n\tEOF"),
        format!("bash <<\\EOF\nrm {F}\nEOF"),
        format!("cat <<\"END MSG\" | bash\nrm {F}\nEND MSG"),
        format!("bash <<< 'rm {F}'"),
        format!("eval rm {F}"),
        // a name the shell makes
        format!("rm {d}/*"),
        format!("cd {d} && rm -f *.md"),
        format!("truncate -s 0 {d}/TO-DOWN????.md"),
        "rm -rf /host-l7r-repo/acad*".to_owned(),
        format!("rm {d}/{{paper.pdf,TO-DOWNLOAD.md}}"),
        format!("rm {d}/{{a,TO-{{UP,DOWN}}LOAD}}.md"),
    ] {
        assert!(bash(&cmd).is_some(), "{cmd}");
    }
    let here = Event {
        name: "PreToolUse".to_owned(),
        input: json!({"tool_name": "Bash", "cwd": d, "tool_input": {"command": "rm TO-DOWNLOAD.md"}}),
    };
    assert_eq!(hit(&here).as_deref(), Some(F));
}

// A target the walk cannot place, and a redirect of a command with no program, are read without a word to go by.
// Asserts DOWNLOAD_COPY_MARKED_BY_GM.sync_alone_writes.
#[test]
fn a_write_with_no_known_place_is_no_hit() {
    assert_eq!(bash("rm $GONE/TO-DOWNLOAD.md"), None);
    assert_eq!(bash("> /tmp/TO-DOWNLOAD.md"), None);
}

// A command that reads the copy, copies it out, or writes beside it passes.
// Asserts DOWNLOAD_COPY_MARKED_BY_GM.sync_alone_writes.
#[test]
fn a_shell_command_that_only_reads_the_copy_is_no_hit() {
    let d = "/host-l7r-repo/academic-sources";
    for cmd in [
        format!("sed -n 1,20p {F}"),
        format!("sed -E 's/a/b/' {F} > /tmp/out"),
        format!("perl -ne 'print if /x/' {F}"),
        format!("dd if={F} of=/tmp/a"),
        format!("rsync -a {F} /tmp/"),
        format!("cp {F} /tmp/a"),
        format!("cp {F} {F}.bak"),
        format!("cat {F} > {F}.tmp"),
        format!("cd {d} && cp TO-DOWNLOAD.md /tmp/ && wc -l TO-DOWNLOAD.md"),
        format!("cp /tmp/paper.pdf {d}/"),
        format!("mv /tmp/paper.pdf {d}/"),
        format!("rm {d}/paper.pdf"),
        format!("rm {d}/*.pdf {d}/{{a,b}}.md"),
        format!("mv {d}/*.pdf /tmp/"),
        format!("cp {F}{{,.bak}}"),
        format!("bash -c 'cp {F} /tmp/a'"),
        format!("bash -c 'cp \"$1\" \"$2\"' _ {F} /tmp/a"),
        format!("bash -c 'rm $3' _ {F}"),
        format!("bash -c 'rm \"$@\"' && cat {F}"),
        format!("echo 'cat {F}' | bash"),
        format!("echo 'rm {F}' | grep rm"),
        format!("printf | sh; cat {F}"),
        format!("bash <<EOF\ngrep Mark {F}\nEOF"),
        format!("git commit -m \"say what bash -c 'rm {F}' does\""),
        format!("ls {d} 2> /tmp/err"),
        format!("diff {F} research/to-download.md | tee /tmp/diff"),
        "rm -rf /tmp/academic-sources".to_owned(),
        format!("python3 -c \"print(open('{F}').read())\""),
    ] {
        assert_eq!(bash(&cmd), None, "{cmd}");
    }
}

// Asserts DOWNLOAD_COPY_MARKED_BY_GM.sync_alone_writes.
#[test]
fn the_refusal_and_the_escape() {
    let run = |cmd: String| {
        let e = event("Bash", &json!({"command": cmd}));
        decide(&e, &Session::from_input(&e.input))
    };
    let refused =
        |got: &[Answer], words: &str| matches!(got, [Answer::Refuse(t)] if t.contains(words));
    assert!(refused(
        &run(format!("echo x >> {F}")),
        "the GM's copy of the download list"
    ));
    assert!(run(format!(
        "echo x >> {F}  # DOWNLOAD_COPY_OK: the GM asked for this repair"
    ))
    .is_empty());
    assert!(refused(
        &run(format!("echo x >> {F}  # DOWNLOAD_COPY_OK")),
        "with no reason"
    ));
    assert!(run(format!("cat {F}")).is_empty());
    assert!(run("ls".to_owned()).is_empty());
    assert!(refused(
        &run("rm -rf /host-l7r-repo/academic-sources".to_owned()),
        "the GM's copy"
    ));
    let file = event("Write", &json!({"file_path": F}));
    assert!(refused(
        &decide(&file, &Session::from_input(&file.input)),
        "the GM's copy"
    ));
    let bare = Event {
        name: "PreToolUse".to_owned(),
        input: json!({"tool_name": "Write", "note": "TO-DOWNLOAD"}),
    };
    assert!(decide(&bare, &Session::from_input(&bare.input)).is_empty());
}
