// The files that repeat a page, written again on `staging`'s tip before the tier takes it (`copies.rs`). The project's program that says which
// are stale is a script here.

use super::*;
use crate::snapshot::copies::{own, synced, synced_by};

const PAGE: &str = "docs/page.md";
// The files that repeat it, whole.
const COPIES: [&str; 2] = [".claude/agents/a.md", ".claude/agents/b.md"];
const HOOK: &str = "#!/bin/sh\nexit 1\n";

// `edit`'s work on `staging`'s tip as one commit, `staging` moved to it.
fn hand(w: &World, subject: &str, edit: &dyn Fn(&Path)) -> String {
    w.hand_in(&format!("{}.txt", subject.replace(' ', "-")));
    let side = w.root.with_file_name("hand");
    edit(&side);
    git(&side, &["add", "-A"]);
    git(&side, &["commit", "-q", "--amend", "-m", subject]);
    let sha = git(&side, &["rev-parse", "HEAD"]);
    git(&w.root, &["update-ref", STAGING, &sha]);
    sha
}

fn put(tree: &Path, path: &str, text: &str) {
    let at = tree.join(path);
    std::fs::create_dir_all(at.parent().unwrap()).unwrap();
    std::fs::write(at, text).unwrap();
}

// A world whose `develop` holds a page and its copies in step, and the project's program that answers for them.
fn world(tag: &str) -> World {
    paged(World::new(tag))
}

fn paged(w: World) -> World {
    let program = format!("agent-copies = \"sh {}\"\n", script(&w).display());
    let at = hand(&w, "the page and its copies", &|side| {
        put(side, ".settings/project/landing.toml", &program);
        for path in [PAGE, COPIES[0], COPIES[1]] {
            put(side, path, "rule one\n");
        }
    });
    git(&w.root, &["update-ref", DEVELOP, &at]);
    w
}

// The project's program, beside the clone.
fn script(w: &World) -> PathBuf {
    w.root.with_file_name("agent-copies.sh")
}

// The program's answer that every copy is stale and should read `text`, as its script prints it.
fn saying(text: &str) -> String {
    let files: serde_json::Map<String, Value> = COPIES
        .iter()
        .map(|c| ((*c).to_owned(), Value::from(text)))
        .collect();
    let said = serde_json::json!({"changed": [PAGE], "files": files});
    format!("cat <<'E'\n{said}\nE\n")
}

fn answers(w: &World, text: &str) {
    std::fs::write(script(w), saying(text)).unwrap();
}

// The page changed to `text` on `staging`, and the program's answer to it.
fn page(w: &World, subject: &str, text: &str) -> String {
    answers(w, text);
    hand(w, subject, &|side| put(side, PAGE, text))
}

// The copies that differ from the page at `rev`.
fn stale_at(w: &World, rev: &str) -> usize {
    let at = |path: &str| git(&w.root, &["show", &format!("{rev}:{path}")]);
    COPIES.iter().filter(|c| at(c) != at(PAGE)).count()
}

// Would catch: a page edited with no agent file written, its snapshot red and every other change held (check-1978, 3227, 3926, 4034);
// the runner's commit unnamed on the row; and one made at every poll.
// Asserts AGENT_SHARED_PROMPT_IN_FILE.copy_written_at_promotion.
#[test]
fn a_page_s_change_is_taken_with_its_copies_written_again() {
    let w = world("tier-copies-page");
    let change = page(&w, "a page", "rule two\n");
    assert_eq!(stale_at(&w, STAGING), 2);
    assert!(step_by(&w, &ByFile::new(&[]), &mut None));
    let tip = staging_at(&w);
    assert_eq!(git(&w.root, &["rev-parse", "staging^"]), change);
    assert_eq!((develop_at(&w), stale_at(&w, DEVELOP)), (tip.clone(), 0));
    assert!(git(&w.root, &["log", "-1", "--format=%b", "staging"]).contains(PAGE));
    let row = &of(&w, "snapshot")[0];
    assert_eq!(row["synced"], serde_json::json!(COPIES));
    assert_eq!(row["changes"], serde_json::json!([change, tip]));
    // work that touches no page adds nothing, and its row names none
    std::fs::write(script(&w), "echo '{\"changed\": [], \"files\": {}}'\n").unwrap();
    let other = w.hand_in("b.txt");
    assert!(step_by(&w, &ByFile::new(&[]), &mut None));
    assert_eq!(staging_at(&w), other);
    assert!(of(&w, "snapshot")[1]["synced"].is_null());
}

// Would catch: the page's change ejected and the runner's copy of it left behind, and the runner's own commit ejected in its place.
// Asserts AGENT_SHARED_PROMPT_IN_FILE.copy_written_at_promotion.
#[test]
fn an_ejected_page_s_copies_are_written_back() {
    let w = world("tier-copies-eject");
    let change = hand(&w, "a red page", &|side| {
        put(side, PAGE, "rule two\n");
        put(side, "bad.txt", "x\n");
    });
    // the page as it reads at the commit asked of: the change's, or any after its ejection
    let (two, one) = (saying("rule two\n"), saying("rule one\n"));
    let by_commit = format!("read -r d s\nif [ \"$s\" = {change} ]; then\n{two}else\n{one}fi\n");
    std::fs::write(script(&w), by_commit).unwrap();
    assert!(step_by(&w, &ByFile::new(&["bad.txt"]), &mut None));
    assert_eq!(of(&w, "eject").len(), 1);
    assert!(own(&w.check_tree(), STAGING));
    assert_eq!(develop_at(&w), staging_at(&w));
    assert_eq!(stale_at(&w, DEVELOP), 0);
    let agent = git(&w.root, &["show", &format!("staging:{}", COPIES[0])]);
    assert_eq!(agent, "rule one");
}

// The sync asked of `staging`'s tip leaves the tip and the tier's tree as they stand.
fn left(w: &World) {
    let s = staging_at(w);
    let tree = brought(&w.common, "").unwrap();
    assert_eq!(synced(&tree, &develop_at(w), s.clone()), Ok(s.clone()));
    assert_eq!(staging_at(w), s);
    assert_eq!(git(&tree, &["status", "--porcelain"]), "");
}

// A page's change whose copies a hook of the repository `w` refuses to have committed.
pub(super) fn refused_by_a_hook(w: World) {
    let w = paged(w);
    page(&w, "a page", "rule two\n");
    let hook = w.common.join("hooks/pre-commit");
    std::fs::create_dir_all(hook.parent().unwrap()).unwrap();
    karo_gate_core::write_executable(&hook, HOOK);
    left(&w);
}

// Would catch: a project's program that fails, or answers what cannot be read or written, stopping the runner or leaving a file half written;
// and one that no list names, or that promotion's tree leaves out as unknown to the kept build, taken for a failure.
// Asserts AGENT_SHARED_PROMPT_IN_FILE.copy_written_at_promotion.
// Asserts MAP_DECISIONS_MARKED_APART.marked_stay_behind.
#[test]
fn an_answer_that_names_no_text_leaves_the_tip_as_it_stands() {
    let w = world("tier-copies-answer");
    page(&w, "a page", "rule two\n");
    let no_text = format!(
        "echo '{{\"files\": {{\"{}\": \"x\", \"{}\": 1}}}}'\n",
        COPIES[0], COPIES[1]
    );
    for said in ["exit 1\n", "echo none\n", "true\n", "echo '{}'\n", &no_text] {
        std::fs::write(script(&w), said).unwrap();
        left(&w);
    }
    answers(&w, "rule two\n");
    hand(&w, "no list", &|side| {
        std::fs::remove_file(side.join(".settings/project/landing.toml")).unwrap();
    });
    left(&w);
}

// Would catch: a copy written past the size bar, which no check asks of the runner's commit before validation refuses `develop` for it.
// Asserts AGENT_SHARED_PROMPT_IN_FILE.copy_written_at_promotion.
// Asserts MARKDOWN_SIZE_CAPPED.bar_refused.
#[test]
fn a_copy_past_the_size_bar_is_not_written() {
    let w = world("tier-copies-bar");
    let long = |lines: usize| "rule two, at some length\n".repeat(lines);
    let tree = brought(&w.common, "").unwrap();
    // the page is within the bar, and a copy with a text of its own is not
    answers(&w, &long(900));
    let s = hand(&w, "a long page", &|side| put(side, PAGE, &long(799)));
    assert_eq!(synced(&tree, &develop_at(&w), s.clone()), Ok(s.clone()));
    assert_eq!(
        (staging_at(&w), git(&tree, &["status", "--porcelain"])),
        (s, String::new())
    );
    let s = page(&w, "a shorter page", &long(600));
    assert_ne!(synced(&tree, &develop_at(&w), s.clone()), Ok(s));
    assert_eq!(stale_at(&w, STAGING), 0);
}

// Would catch: a hand-in that lands while the copies are written overwritten or left out, and a runner that never gives up.
// Asserts AGENT_SHARED_PROMPT_IN_FILE.copy_written_at_promotion.
#[test]
fn a_tip_that_moves_meanwhile_is_asked_again_and_then_taken_as_it_stands() {
    let w = world("tier-copies-moved");
    let s = page(&w, "a page", "rule two\n");
    let tree = brought(&w.common, "").unwrap();
    let later = RefCell::new(Vec::new());
    let ask = |s: String, most: usize| {
        synced_by(&tree, &develop_at(&w), s, &|| {
            let n = later.borrow().len();
            if n < most {
                later.borrow_mut().push(w.hand_in(&format!("l{n}.txt")));
            }
        })
        .unwrap()
    };
    let to = ask(s, 1);
    assert_eq!(to, staging_at(&w));
    assert_eq!(git(&w.root, &["rev-parse", "staging^"]), later.borrow()[0]);
    assert_eq!(stale_at(&w, STAGING), 0);
    // every swap lost: the last tip is taken, unwritten
    let s = page(&w, "a page again", "rule three\n");
    let to = ask(s, usize::MAX);
    assert_eq!(Some(&to), later.borrow().last());
    assert_eq!((staging_at(&w), stale_at(&w, STAGING)), (to, 2));
}

// Would catch: a runner killed once its commit is made, or once `staging` holds it, that writes the copies twice, loses the page's change
// or names no file on the row.
// Asserts AGENT_SHARED_PROMPT_IN_FILE.copy_written_at_promotion.
#[test]
fn a_runner_killed_while_it_writes_the_copies_ends_with_one_commit_of_them() {
    for swapped in [false, true] {
        let w = world(&format!("tier-copies-killed-{swapped}"));
        let change = page(&w, "a page", "rule two\n");
        let tree = brought(&w.common, "").unwrap();
        let ended = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
            synced_by(&tree, &develop_at(&w), change.clone(), &|| {
                assert!(swapped);
            })
        }));
        assert_eq!(ended.is_ok(), swapped);
        assert_eq!(staging_at(&w) == change, !swapped);
        assert!(step_by(&w, &ByFile::new(&[]), &mut None));
        assert_eq!(git(&w.root, &["rev-parse", "staging^"]), change);
        assert_eq!((develop_at(&w), stale_at(&w, DEVELOP)), (staging_at(&w), 0));
        assert_eq!(of(&w, "snapshot")[0]["synced"].as_array().unwrap().len(), 2);
    }
}
