// Tests of the projects a container holds. The projects are made up, and stand in a scratch directory.

use std::path::{Path, PathBuf};

use karo_os::tempdir::TempDir;

use super::{add, resolve, Projects};

const LN: [&str; 1] = ["ln"];

// A scratch directory, links resolved, with the list of one project, `tools`, whose folder is there and whose path is not.
fn world(tag: &str) -> (TempDir, PathBuf) {
    let dir = TempDir::new(tag);
    let top = dir.path().canonicalize().unwrap();
    std::fs::create_dir_all(top.join("shared/tools")).unwrap();
    std::fs::create_dir_all(top.join(".settings/project")).unwrap();
    std::fs::write(list(&top), text(&top, "", "")).unwrap();
    (dir, top)
}

fn list(top: &Path) -> PathBuf {
    top.join(".settings/project/projects.toml")
}

fn text(top: &Path, other: &str, more: &str) -> String {
    let at = top.display();
    format!("shared = \"{at}/shared\"\nfactory = \"tools\"\nother = \"{other}\"\n\n[projects.tools]\npath = \"{at}/tools\"\nfolder = \"tools\"\n{more}")
}

fn row(top: &Path, name: &str, path: &str, folder: &str) -> String {
    let path = top.join(path);
    format!(
        "[projects.{name}]\npath = \"{}\"\nfolder = \"{folder}\"\n",
        path.display()
    )
}

// Catches a project not known by one of its two names, while its path is a link or once it is a directory of its own as a mount is, and a
// file not yet there, or a place reached by `..`, given to the wrong project.
// Asserts NO_MACHINE_PATH_IN_CODE.no_machine_constant.
#[test]
fn a_project_is_known_by_its_path_and_its_folder_before_a_remake_and_after() {
    let (_dir, top) = world("projects-names");
    let shop = top.join("shop");
    let path = shop.to_str().unwrap();
    add(&top, ["shop", path, "shop"], &LN).unwrap();
    let projects = Projects::of_tree(&top).unwrap();
    let folder = top.join("shared/shop");
    let known = |place: PathBuf| projects.find(&place).map(|(p, at)| (p.name.clone(), at));
    for remade in [false, true] {
        if remade {
            std::fs::remove_file(&shop).unwrap();
            std::fs::create_dir(&shop).unwrap();
        }
        for name in [&shop, &folder] {
            assert_eq!(known(name.clone()), Some(("shop".to_owned(), shop.clone())));
            let new = known(name.join("new/a.txt"));
            assert_eq!(new, Some(("shop".to_owned(), shop.join("new/a.txt"))));
            assert_eq!(known(name.join("none/../../elsewhere/b")), None);
        }
        assert!(projects.same(&shop.join("a"), &folder.join("a")));
        assert!(!projects.same(&shop.join("a"), &folder.join("b")));
        assert!(!projects.same(&shop, &top.join("shared/tools")));
    }
    assert_eq!(known(top.join("shared")), None);
    assert_eq!(known(top.join("shopping")), None);
}

// Catches a link that leads out of a project taken for a place in it, whether or not what it leads to is there, and a circle of links
// followed for ever.
// Asserts NO_MACHINE_PATH_IN_CODE.no_machine_constant.
#[test]
fn a_link_is_judged_by_where_it_leads() {
    let (_dir, top) = world("projects-links");
    let tools = top.join("shared/tools");
    let link = |to: &Path, at: &str| std::os::unix::fs::symlink(to, tools.join(at)).unwrap();
    let notes = top.join("shared/notes");
    std::fs::create_dir(&notes).unwrap();
    link(&notes, "out");
    link(Path::new("../notes/new.md"), "out-new");
    link(Path::new("b"), "a");
    link(Path::new("a"), "b");
    let projects = Projects::of_tree(&top).unwrap();
    assert_eq!(resolve(&tools.join("out-new")), notes.join("new.md"));
    for out in ["out", "out/x", "out-new"] {
        assert_eq!(projects.find(&tools.join(out)), None);
    }
    assert!(projects.find(&tools.join("a/x")).is_some());
    // a project's path turned to another folder is that folder
    std::os::unix::fs::symlink(&notes, top.join("tools")).unwrap();
    assert_eq!(projects.find(&top.join("tools/x")), None);
}

// Catches the setting of the other project worked passed over, and one that names no row, or the tools' own, read as none.
// Asserts NO_MACHINE_PATH_IN_CODE.no_machine_constant.
#[test]
fn the_other_project_worked_is_the_one_named() {
    let (_dir, top) = world("projects-worked");
    let shop = row(&top, "shop", "shop", "shop");
    let worked = |other: &str| {
        let projects = Projects::read(&text(&top, other, &shop))?;
        assert_eq!(projects.all().len(), 2);
        let names: Vec<String> = projects.worked().iter().map(|p| p.name.clone()).collect();
        Ok::<_, String>(names.join(" "))
    };
    assert_eq!(worked("").unwrap(), "tools");
    assert_eq!(worked("shop").unwrap(), "tools shop");
    assert_eq!(worked("inn").unwrap_err(), "no project `inn` is listed");
    assert!(worked("tools").unwrap_err().contains("not the same"));
}

// Catches a list that is broken, or missing, read as one of fewer projects, and two rows that would both be the project of one place.
// Asserts MISSING_SETTINGS_RECORD_SAID.never_read_as_unset.
#[test]
fn a_broken_list_is_said() {
    let (_dir, top) = world("projects-broken");
    let no_path = "[projects.shop]\nfolder = \"shop\"\n".to_owned();
    let shares = "shares a place with `tools`";
    for (more, why) in [
        (no_path, "`path` is not given as a text"),
        (row(&top, "shop", "tools/shop", "shop"), shares),
        (row(&top, "shop", "shop", "tools"), shares),
        (row(&top, "shop", "a/../shop", "shop"), "is no full path"),
        (row(&top, "shop", "shop", "../shop"), "is no full path"),
        (row(&top, "shop", "shop", ""), "is no full path"),
    ] {
        std::fs::write(list(&top), text(&top, "", &more)).unwrap();
        let said = Projects::of_tree(&top).unwrap_err();
        assert!(said.contains("projects.toml cannot be read: "), "{said}");
        assert!(said.contains(why), "{said}");
    }
    assert!(Projects::read("<<<<<<< ours\n").is_err());
    std::fs::remove_file(list(&top)).unwrap();
    let said = Projects::of_tree(&top).unwrap_err();
    assert!(said.contains("in the tools' own repository"), "{said}");
}

// Catches a refused project left half listed, one that replaces what stands at its path, and a second run, as after a remake that
// mounted nothing, that lists it twice or makes no link.
// Asserts NO_MACHINE_PATH_IN_CODE.no_machine_constant.
#[test]
fn a_project_is_added_whole_or_not_at_all() {
    let (_dir, top) = world("projects-add");
    let before = std::fs::read_to_string(list(&top)).unwrap();
    let shop = top.join("shop");
    let path = shop.to_str().unwrap();
    let row = ["shop", path, "shop"];
    let refused = |row: [&str; 3], link: &[&str]| add(&top, row, link).unwrap_err();
    std::fs::create_dir(&shop).unwrap();
    assert!(refused(row, &LN).contains("is there already"));
    std::fs::remove_dir(&shop).unwrap();
    assert!(refused(row, &["false"]).contains("no link at"));
    assert!(refused(row, &["no-such-program"]).starts_with("no-such-program: "));
    assert!(refused(["a shop", path, "shop"], &LN).contains("letters"));
    assert!(refused(["shop", path, "tools"], &LN).contains("shares a place"));
    assert_eq!(std::fs::read_to_string(list(&top)).unwrap(), before);

    add(&top, row, &LN).unwrap();
    let after = std::fs::read_to_string(list(&top)).unwrap();
    assert!(after.starts_with(&before) && after.contains("[projects.shop]"));
    assert_eq!(shop.canonicalize().unwrap(), top.join("shared/shop"));
    // again with its link there, then with the link gone
    add(&top, row, &["false"]).unwrap();
    std::fs::remove_file(&shop).unwrap();
    add(&top, ["shop", "", ""], &LN).unwrap();
    assert!(shop.is_symlink());
    assert_eq!(std::fs::read_to_string(list(&top)).unwrap(), after);
    assert!(refused(["shop", path, "store"], &LN).contains("another path or folder"));
    // a new one's own, where neither is given: `/inn` is not made, the link being refused
    let said = refused(["inn", "", ""], &["false"]);
    assert!(said.contains("no link at /inn: ") && top.join("shared/inn").is_dir());
    let no_list = add(&top.join("none"), row, &LN).unwrap_err();
    assert!(no_list.contains("projects.toml: "));
}

// Catches this repository's own list gone or broken, or one that names no project for the tools.
// Asserts NO_MACHINE_PATH_IN_CODE.no_machine_constant.
#[test]
fn this_repository_s_own_list_holds_the_tools() {
    let top = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../../..");
    let projects = Projects::of_tree(&top).unwrap();
    let tools = projects.worked()[0];
    assert!(projects.same(&tools.path, &tools.folder));
}
