// A mend is owed only once its questions are answered, and closed by the batch that passes with it or by its ejection.

use std::path::{Path, PathBuf};

use karo_gate_core::ci::fixtures::{git, held, put};
use karo_gate_core::Reply;
use karo_gate_land_base::branches::{DEVELOP, STAGING};
use karo_lane::owed_due::mend::standing;
use serde_json::json;

use super::{cli, passed, Ask, QUESTIONS};
use crate::tier::line;

struct World {
    _dir: karo_os::tempdir::TempDir,
    root: PathBuf,
    common: PathBuf,
}

fn commit(root: &Path, file: &str) -> String {
    put(root, file, "x\n");
    git(root, &["add", "-A"]);
    git(root, &["commit", "-qm", file]);
    git(root, &["rev-parse", "HEAD"])
}

impl World {
    // `develop` at the start, `staging` two commits on: a mend of a tool, then one of a page. check-7 stands red.
    fn new(tag: &str) -> (Self, String, String) {
        let dir = karo_os::tempdir::TempDir::new(tag);
        let root = dir.join("clone");
        std::fs::create_dir_all(&root).unwrap();
        held(&root, &["-b", "main"]);
        for (k, v) in [("user.email", "t@t"), ("user.name", "t")] {
            git(&root, &["config", k, v]);
        }
        let start = commit(&root, "a");
        let tool = commit(&root, "rust/gate/list.json");
        let page = commit(&root, "docs/page.md");
        git(&root, &["update-ref", DEVELOP, &start]);
        git(&root, &["update-ref", STAGING, &page]);
        let common = root.join(".git");
        let red =
            json!({"id": "check-7", "code": 2, "red": ["builder-steps"], "attempt": "/x.log"});
        line(&common, "run", &red).unwrap();
        let w = Self {
            _dir: dir,
            root,
            common,
        };
        (w, tool, page)
    }

    fn ask(&self, change: &str, batches: &str, answers: &str) -> Reply {
        let ask = Ask {
            change: change.to_owned(),
            batches: batches.to_owned(),
            answers: answers.to_owned(),
        };
        cli(&self.common, &self.root, &ask, 60)
    }
}

const FOUR: &str = "1. builder-steps, built of develop\n2. no, by develop-fix\n3. builder-steps turns green\n4. yes, it is\n";

// Fails where a tool's mend is not said to be out of the next batch's reach: the fault of 2026-12-28.
// Asserts COORDINATOR_KEPT_AWAKE.mend_owed_till_passed.
#[test]
fn the_questions_say_whether_the_mend_acts_in_the_tools_that_judge() {
    let (w, tool, page) = World::new("mend-asked");
    let said = w.ask(&tool, "", "").stdout;
    assert!(QUESTIONS.iter().all(|q| said.contains(q)));
    assert!(said.contains("check-7 red in builder-steps (/x.log)"));
    assert!(said.contains("1 file(s) of the tools' own code, rust/gate/list.json first"));
    let said = w.ask(&page, "check-7", "").stdout;
    assert!(said.contains("it changes none of the tools' own code"));
    assert!(standing(&w.common).is_empty());
    // the page asks what the command asks, in the same words
    let list = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../../..")
        .join(karo_lane::owed_due::mend::PAGE);
    let list = std::fs::read_to_string(list).unwrap().replace('`', "");
    assert!(QUESTIONS.iter().all(|q| list.contains(q)));
}

// Asserts COORDINATOR_KEPT_AWAKE.mend_owed_till_passed.
#[test]
fn a_mend_is_owed_once_answered_and_closed_by_its_batch_or_its_ejection() {
    let (w, tool, page) = World::new("mend-kept");
    put(
        &w.root,
        "short.md",
        "1. builder-steps, built of develop\n2. no\n",
    );
    put(&w.root, "four.md", FOUR);
    let late = commit(&w.root, "late");
    for (got, why) in [
        (w.ask("", "", ""), "make promotion-mend C="),
        (w.ask("none", "", ""), "none names no commit"),
        (w.ask(&late, "", ""), "is not on staging"),
        (w.ask(&tool, "check-8", ""), "no red run of check-8"),
        (w.ask(&tool, "", "gone.md"), "gone.md: "),
        (w.ask(&tool, "", "short.md"), "number: 2. 3. 4. (docs"),
    ] {
        assert!(got.code == 2 && got.stderr.contains(why), "{}", got.stderr);
    }
    let at = |to: &str| passed(&w.common, &w.root, "check-9", to, 90).unwrap();
    at(&tool);
    for c in [&tool, &page] {
        let said = w.ask(c, "", "four.md");
        assert!(said.stdout.contains("not fixed yet"), "{}", said.stderr);
    }
    assert_eq!(standing(&w.common).len(), 2);
    // the batch holds the first alone
    at(&tool);
    assert_eq!(standing(&w.common), [(2, page.clone())]);
    line(&w.common, "moved", &json!({"id": "check-9"})).unwrap();
    assert!(w.ask(&page, "", "").stderr.contains("does not stand red"));
    let gone = json!({"utc": "2026-12-28T00:00:00Z", "event": "eject", "change": page});
    let log = crate::log::path(&w.common);
    let text = std::fs::read_to_string(&log).unwrap() + &gone.to_string() + "\n";
    std::fs::write(&log, text).unwrap();
    at(&tool);
    let list = std::fs::read_to_string(w.common.join(karo_lane::owed_due::FILE)).unwrap();
    assert!(standing(&w.common).is_empty());
    assert!(list.contains("fixed: check-9 passed with it") && list.contains("it was ejected"));
}
