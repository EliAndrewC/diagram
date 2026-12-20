// WHICH FILES HAVE A COMMENT FORM, AND WHAT OPENS IT: the one table (495 T92) that the close-out's scope (the plan crate's
// `procedure/close/scope.rs`, and `procedure/apply.rs`) and the comments-alone rule ([`super::only`]: `rust comments` and a light
// tree's hand-in) both read. WHY: each held its own, and a conversion citing `rust/guard/Cargo.toml` in a `#` comment was in scope by
// the one and code by the other, so a light tree could not hand it in (495 T87's dry run).

// Whether `text` opens with the `#!` line of a shell or Python, run by its path or through `env` (495 T66).
fn hash_script(text: &str) -> bool {
    let line = text.lines().next().and_then(|l| l.strip_prefix("#!"));
    let mut words = line.unwrap_or_default().split_whitespace();
    let program = words
        .find(|w| !w.starts_with('-') && !w.ends_with("/env"))
        .and_then(|w| w.rsplit('/').next())
        .unwrap_or_default();
    ["sh", "bash", "dash", "ksh", "zsh"].contains(&program) || program.starts_with("python")
}

// The comment opener of `path`'s kind of file, none where it has no comment form the checks read. A name with no extension is
// known by its first line, `text` giving the file's text (495 T66). WHY: 495 T62's hand-in was refused for comment lines alone in
// `scripts/git-hooks/pre-commit`, a bash script.
pub fn opener(path: &str, text: &dyn Fn() -> Option<String>) -> Option<&'static str> {
    let name = path.rsplit('/').next().unwrap_or(path);
    let ext = name.rsplit_once('.').map_or("", |(_, e)| e);
    match ext {
        "rs" => Some("//"),
        "sh" | "py" | "mk" | "toml" | "yml" | "yaml" => Some("#"),
        "md" => Some("<!--"),
        _ if name == "Makefile" => Some("#"),
        _ if !name.contains('.') && text().is_some_and(|t| hash_script(&t)) => Some("#"),
        _ => None,
    }
}
