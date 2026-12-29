// Tests of the command line of `make project-add`; what it does is tested beside `karo_project::projects`.

use karo_os::tempdir::TempDir;

use super::cli;

// Catches a path or a folder given and passed over, a refusal told as done, and a call with no name taken for one.
// Asserts NO_MACHINE_PATH_IN_CODE.no_machine_constant.
#[test]
fn a_project_is_added_by_the_words_given() {
    let dir = TempDir::new("project-add");
    let top = dir.path().canonicalize().unwrap();
    let list = top.join(".settings/project/projects.toml");
    std::fs::create_dir_all(list.parent().unwrap()).unwrap();
    let at = top.display();
    let text = format!("shared = \"{at}/shared\"\nfactory = \"tools\"\nother = \"\"\n[projects.tools]\npath = \"{at}/tools\"\nfolder = \"tools\"\n");
    std::fs::write(&list, text).unwrap();
    let ask = |args: &[&str]| {
        let args: Vec<String> = args.iter().map(|a| (*a).to_owned()).collect();
        // through the verb's own arm where nothing is to be linked, since that arm links as root
        let done = if args.len() == 3 && !args[1].is_empty() {
            cli(&args, &top, &["ln"])
        } else {
            crate::cli("project-add", &args, &top)
        };
        (done.code, done.stdout, done.stderr)
    };
    assert_eq!(ask(&[]).0, 2);
    let shop = format!("{at}/shop");
    let (code, out, _) = ask(&["shop", &shop, "store"]);
    assert!(code == 0 && out.starts_with("shop: "), "{out}");
    let leads = top.join("shop").canonicalize().unwrap();
    assert_eq!(leads, top.join("shared/store"));
    // neither given: the listed row's own
    let (code, out, _) = ask(&["shop", "", ""]);
    let held = code == 0 && out.starts_with(&format!("shop: {shop} leads"));
    assert!(held, "{out}");
    let (code, _, why) = ask(&["shop", "", "shop"]);
    assert!(code == 1 && why.contains("another path or folder"), "{why}");
}
