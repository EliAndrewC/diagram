//! A crate named by its bare name (461 T264): `make builder-checks CRATE=rustc` ran cargo on `<tree>/rustc/Cargo.toml` and failed
//! with "manifest path ... does not exist" and no fix. Each `--crate` word that names no crate is now looked up by its last word
//! among the packages under `rust/`: a bare name one crate bears is that crate, said on one line; any other miss is refused with
//! the exact `CRATE="<path>"` to pass (a check that fails in a known way prints the concrete fix).

use std::fmt::Write as _;
use std::path::Path;

/// Does `word` name a crate under `root` as given: a directory holding a `Cargo.toml`, or the manifest itself?
fn stands(root: &Path, word: &str) -> bool {
    if word.ends_with("Cargo.toml") {
        root.join(word).is_file()
    } else {
        root.join(word).join("Cargo.toml").is_file()
    }
}

/// The crate directories under `rust/` whose last word is `name`, relative to `root`.
fn bearing(root: &Path, name: &str) -> Vec<String> {
    super::crates(root, &[])
        .iter()
        .filter_map(|m| m.parent())
        .filter(|d| d.file_name().is_some_and(|n| n == name))
        .map(|d| d.strip_prefix(root).unwrap_or(d).display().to_string())
        .collect()
}

/// One word of a `--crate` value: itself where it stands, the one crate its bare name names, or the refusal with the fix.
fn one(root: &Path, word: &str, said: &mut String) -> Result<String, String> {
    if stands(root, word) {
        return Ok(word.to_owned());
    }
    let name = word.trim_end_matches("Cargo.toml").trim_end_matches('/');
    let last = name.rsplit('/').next().unwrap_or(name);
    let found = bearing(root, last);
    match found.as_slice() {
        [only] if !name.contains('/') => {
            let _ = writeln!(said, "rust-checks: --crate {word} is {only}");
            Ok(only.clone())
        }
        [] => Err(format!(
            "rust-checks: --crate {word} names no crate - no {word}/Cargo.toml in the tree, and no crate under rust/ is named {last}; pass a crate's directory from the tree's root, as CRATE=\"rust/gate/crates/rustc\"\n"
        )),
        _ => Err(format!(
            "rust-checks: --crate {word} names no crate as given - pass its directory: {}\n",
            found
                .iter()
                .map(|f| format!("CRATE=\"{f}\""))
                .collect::<Vec<_>>()
                .join(" or ")
        )),
    }
}

/// `args` with every `--crate` value's words resolved, and the lines saying each word resolved; or the first refusal.
pub(super) fn resolve(root: &Path, args: &[String]) -> Result<(Vec<String>, String), String> {
    let (mut out, mut said) = (Vec::with_capacity(args.len()), String::new());
    let mut words = args.iter();
    while let Some(word) = words.next() {
        out.push(word.clone());
        if word == "--crate" {
            if let Some(value) = words.next() {
                let each = value
                    .split_whitespace()
                    .map(|w| one(root, w, &mut said))
                    .collect::<Result<Vec<_>, _>>()?;
                out.push(each.join(" "));
            }
        }
    }
    Ok((out, said))
}
