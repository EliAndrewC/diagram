// 499 T20: a builder's whole read of a file over the bar (the knob `builder-read-bar`, 8,000 bytes) - a Read with no range, a `cat`
// the call shows - is refused naming the file's bytes and lines and the ranged read; a part read, a small file, an image, a file the
// brief names, a cat piped on or written away, the escapes, the main session and a bar of 0 pass.

use serde_json::json;

use super::{put, refusal, world, World};

// A file of `lines` lines of 100 bytes each in the builder's tree, at `name`.
fn file(w: &World, name: &str, lines: usize) -> std::path::PathBuf {
    let path = w.tree.join(name);
    put(&path, &format!("{}\n", "x".repeat(99)).repeat(lines));
    path
}

fn read(w: &World, input: &serde_json::Value) -> Vec<l7r_hooks::protocol::Answer> {
    w.ask("a1", "Read", input, &w.clone)
}

#[test]
fn a_whole_read_over_the_bar_is_refused_naming_its_size_and_the_ranged_read() {
    let w = world("whole", &["T06"], "");
    let big = file(&w, "src/big.rs", 120);
    let said = read(&w, &json!({ "file_path": big }));
    let text = refusal(&said).expect("a whole Read refused");
    assert!(
        text.contains(&format!("{} (12000 bytes, 120 lines)", big.display())),
        "{text}"
    );
    assert!(text.contains("over 8000 bytes by its part"), "{text}");
    assert!(text.contains("grep -n '<words>' <file>"), "{text}");
    assert!(text.contains("sed -n '<a>,<b>p'"), "{text}");
    assert!(text.contains("Read tool's offset and limit"), "{text}");
    assert!(
        text.contains("the brief line `WHOLE_READ_OK: <reason>`"),
        "{text}"
    );
    let tree = w.tree.display();
    for cmd in [
        format!("cd {tree} && cat src/big.rs"),
        format!("cat -n {}", big.display()),
        format!("cd {tree} && cat src/big.rs; echo done"),
    ] {
        let said = w.bash(&cmd);
        let text = refusal(&said).unwrap_or_else(|| panic!("refused: {cmd}"));
        assert!(text.contains("12000 bytes"), "{text}");
        assert!(!text.contains("offset and limit"), "{text}");
        assert!(
            text.contains("WHOLE_READ_OK=\"<reason>\" in the command"),
            "{text}"
        );
    }
}

#[test]
fn a_part_read_a_small_file_an_image_and_a_cat_piped_on_pass() {
    let w = world("whole-pass", &["T06"], "");
    let big = file(&w, "src/big.rs", 120);
    file(&w, "src/small.rs", 80);
    let png = file(&w, "map.PNG", 200);
    let tree = w.tree.display();
    assert!(read(&w, &json!({"file_path": big, "offset": 1, "limit": 50})).is_empty());
    assert!(read(&w, &json!({"file_path": big, "limit": 50})).is_empty());
    assert!(read(&w, &json!({ "file_path": png })).is_empty());
    assert!(read(&w, &json!({"file_path": w.tree.join("src/small.rs")})).is_empty());
    assert!(read(&w, &json!({"file_path": w.tree.join("src/none.rs")})).is_empty());
    assert!(read(&w, &json!({ "file_path": "" })).is_empty());
    for cmd in [
        format!("cd {tree} && cat src/big.rs | grep -n x"),
        format!("cd {tree} && cat src/big.rs > copy.rs 2>/dev/null"),
        format!("cd {tree} && cat src/small.rs"),
        format!("cd {tree} && cat < src/big.rs | wc -l"),
        format!("cd {tree} && cat <<'X'\nsrc/big.rs\nX"),
        format!("cd {tree} && sed -n '1,40p' src/big.rs"),
        "cat /none/x".to_owned(),
        "cd && cat".to_owned(),
        "echo 'unclosed".to_owned(),
        // a segment of assignments alone, and one shlex cannot read, name no file
        format!("cd {tree} && X=1 && cat src/small.rs"),
        format!("cd {tree} && cat src/small.rs && echo \"open"),
    ] {
        let said = w.bash(&cmd);
        assert!(said.is_empty(), "{cmd}: {said:?}");
    }
    // the main session and an agent with no marker are no builder
    assert!(w
        .ask("", "Read", &json!({ "file_path": big }), &w.clone)
        .is_empty());
    assert!(w
        .ask("a9", "Read", &json!({ "file_path": big }), &w.clone)
        .is_empty());
}

#[test]
fn a_file_the_brief_orders_read_whole_is_read_whole() {
    let w = world(
        "whole-named",
        &["T06"],
        "Read first: scripts/container/builder/common.md, fix.md.\nREPORT to x/470-T06.md as scripts/container/builder-report-format.md says.\nTHE TASK: mend src/big.rs, its figures in results.md",
    );
    let common = file(&w, "scripts/container/builder/common.md", 200);
    let fix = file(&w, "scripts/container/builder/fix.md", 200);
    let format = file(&w, "scripts/container/builder-report-format.md", 200);
    assert!(read(&w, &json!({ "file_path": common })).is_empty());
    assert!(read(&w, &json!({ "file_path": format })).is_empty());
    assert!(w
        .bash(&format!("cat {} {}", common.display(), fix.display()))
        .is_empty());
    // a near name, and files the brief names outside the lines that order a read: working reads, refused
    for name in [
        "scripts/container/builder/prefix.md",
        "src/big.rs",
        "results.md",
    ] {
        let other = file(&w, name, 200);
        assert!(
            refusal(&read(&w, &json!({ "file_path": other }))).is_some(),
            "{name}"
        );
    }
}

#[test]
fn the_escapes_and_a_bar_of_0_pass_the_read() {
    let w = world(
        "whole-escape",
        &["T06"],
        "WHOLE_READ_OK: the whole table is compared",
    );
    let big = file(&w, "big.md", 120);
    assert!(read(&w, &json!({ "file_path": big })).is_empty());
    let cat = format!("cat {}", big.display());
    assert!(w
        .bash(&format!(
            "{cat}  # WHOLE_READ_OK: the whole table is compared"
        ))
        .is_empty());
    let bare = w.bash(&format!("{cat}  # WHOLE_READ_OK"));
    assert!(refusal(&bare).is_some_and(|t| t.contains("WHOLE_READ_OK")));
    // the shell has no brief grant: the token goes in the command
    assert!(refusal(&w.bash(&cat)).is_some());
    put(
        &w.clone.join("docs/settings/switches.json"),
        &json!({"builder-read-bar": {"state": "0"}}).to_string(),
    );
    assert!(w.bash(&cat).is_empty());
}
