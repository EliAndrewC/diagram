// Tests of the lists a project hands over. The projects are made up.

use std::path::Path;

use l7r_os::tempdir::TempDir;

use super::{file, line, read, Listed, COMMANDS, REVIEWS};

fn put(top: &Path, rel: &str, text: &str) {
    let at = top.join(rel);
    std::fs::create_dir_all(at.parent().unwrap()).unwrap();
    std::fs::write(at, text).unwrap();
}

// Catches a list read out of its order, and a project with no list taken for a broken one.
// Asserts MISSING_SETTINGS_RECORD_SAID.never_read_as_unset.
#[test]
fn each_program_is_read_in_the_list_s_order() {
    let dir = TempDir::new("listed-order");
    let top = dir.path();
    assert_eq!(read(top, "checks"), Ok(Vec::new()));
    put(
        top,
        &file("checks"),
        "weigh = \"tools/weigh all\"\nadd = \"add\"\n",
    );
    let listed = |name: &str, command: &str| Listed {
        name: name.to_owned(),
        command: command.to_owned(),
        list: top.join(".settings/project/checks.toml"),
        top: top.to_path_buf(),
    };
    let both = [listed("weigh", "tools/weigh all"), listed("add", "add")];
    assert_eq!(read(top, "checks").unwrap(), both);
    assert_eq!(both[1].program(), ("add".to_owned(), Vec::new()));
    let built = listed("tell", "tools/start project rust/shop/stock tell");
    assert_eq!(built.folder(), Some("rust/shop/stock"));
    assert_eq!(both.map(|l| l.folder().is_some()), [false, false]);
}

// Catches a list that cannot be read taken for an empty one, each of whose checks would then pass unasked.
// Asserts MISSING_SETTINGS_RECORD_SAID.never_read_as_unset.
#[test]
fn a_list_that_is_broken_or_missing_is_said() {
    let dir = TempDir::new("listed-broken");
    let top = dir.path();
    let rel = file("checks");
    for (text, why) in [
        ("<<<<<<< ours\n", ""),
        ("add = 3\n", "`add` names no program"),
        ("add = \" \"\n", "`add` names no program"),
        ("[add]\nrun = \"a\"\n", "`add` names no program"),
    ] {
        put(top, &rel, text);
        let said = read(top, "checks").unwrap_err();
        let opening = format!("{} cannot be read: ", top.join(&rel).display());
        assert!(said.starts_with(&opening) && said.ends_with(why), "{said}");
    }
    std::fs::remove_file(top.join(&rel)).unwrap();
    std::fs::create_dir(top.join(&rel)).unwrap();
    assert!(read(top, "checks").unwrap_err().contains("cannot be read"));
    std::fs::remove_dir(top.join(&rel)).unwrap();
    put(top, crate::settings::PROJECT_MARK, "");
    assert_eq!(
        read(top, "checks"),
        Err(crate::settings::missing(top, &rel).unwrap())
    );
}

// Catches a tree older than the list left with none of its project's programs, or sent to a path it does not have.
// Asserts MISSING_SETTINGS_RECORD_SAID.never_read_as_unset.
#[test]
fn an_older_tree_is_asked_as_its_checkout_has_it() {
    let dir = TempDir::new("listed-older");
    let shop = dir.path().join("shop");
    let old = shop.join(".worktrees/b1");
    std::fs::create_dir_all(shop.join(".git/worktrees/b1")).unwrap();
    let link = format!("gitdir: {}\n", shop.join(".git/worktrees/b1").display());
    put(&old, ".git", &link);
    put(&old, crate::settings::PROJECT_MARK, "");
    put(&shop, &file("checks"), "weigh = \"tools/weigh all\"\n");
    let weigh = &read(&old, "checks").unwrap()[0];
    let at = |top: &Path| top.join("tools/weigh").to_string_lossy().into_owned();
    assert_eq!(weigh.program(), (at(&shop), vec!["all"]));
    // its own copy, older than the line, may not know the words the line gives it
    put(&old, "tools/weigh", "");
    assert_eq!(weigh.program().0, at(&shop));
}

// Catches this repository's own list gone or broken, or a program in it moved with its line left behind.
// Asserts MISSING_SETTINGS_RECORD_SAID.never_read_as_unset.
#[test]
fn this_project_s_own_commands_are_there() {
    let top = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../../..");
    let mut all = read(&top, COMMANDS).unwrap();
    assert!(all.iter().any(|l| l.name == "reviews-owed"));
    let reviews = read(&top, REVIEWS).unwrap();
    assert!(reviews.iter().any(|l| l.name == "owed"));
    all.extend(reviews);
    assert!(all.iter().all(|l| Path::new(&l.program().0).is_file()));
}

// Catches a tree from before a line judged with no answer and nothing said, where its checkout or that checkout's coordinator has the line.
// Asserts MISSING_SETTINGS_RECORD_SAID.never_read_as_unset.
#[test]
fn a_line_an_older_list_lacks_is_its_checkouts_or_an_error() {
    let dir = TempDir::new("listed-line");
    let shop = dir.path().join("shop");
    let old = shop.join(".worktrees/b1");
    std::fs::create_dir_all(shop.join(".git/worktrees/b1")).unwrap();
    let link = format!("gitdir: {}\n", shop.join(".git/worktrees/b1").display());
    put(&old, ".git", &link);
    let from = |name: &str| line(&old, "checks", name).map(|l| l.map(|l| l.top));
    assert_eq!(from("add"), Ok(None), "no list");
    put(&old, &file("checks"), "add = \"add\"\n");
    assert_eq!(from("add"), Ok(Some(old.clone())));
    let why = from("weigh").unwrap_err();
    assert!(why.contains("no line `weigh`"), "{why}");
    let coordinator = shop.join(".worktrees/coordinator");
    put(&coordinator, &file("checks"), "weigh = \"weigh\"\n");
    assert_eq!(from("weigh"), Ok(Some(coordinator)));
    put(&shop, &file("checks"), "weigh = \"weigh\"\n");
    assert_eq!(from("weigh"), Ok(Some(shop.clone())));
}
