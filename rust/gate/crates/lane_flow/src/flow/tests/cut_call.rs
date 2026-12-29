// A hand-in whose call was cut at its time limit goes on, and the same words asked after its real release are told how it ended, with
// nothing started again.

use std::os::unix::process::CommandExt as _;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::time::Duration;

use karo_os::signal::{send, Target, SIGKILL};

use super::{handed, World, STAGING};

// The run a cut call leaves going stands in a session of its own, so it must end by itself when the test ends before it opens the gate, by
// a panic or a kill: otherwise its processes wait for good.
#[test]
fn a_cut_hand_in_whose_test_is_gone_ends_and_leaves_no_process() {
    let w = World::new("flow-cut-call-gone");
    let at = w.root.display().to_string();
    let asked = Asked::of(&w);
    assert!(asked.cut(&asked.stand_in));
    assert!(karo_base::poll::named(&at));
    drop(w);
    assert!(karo_base::poll::until(
        Duration::from_secs(30),
        Duration::from_millis(50),
        || !karo_base::poll::named(&at)
    ));
}

// A world's hand-in whose recipe says it `began`, stands at its `gate` and ends green.
struct Asked {
    side: PathBuf,
    tree: PathBuf,
    stand_in: PathBuf,
}

impl Asked {
    fn of(w: &World) -> Self {
        let side = w.common.join("cut-call");
        std::fs::create_dir_all(&side).unwrap();
        // the run stands at its gate while the real hand-in does its work and frees the tree, then ends
        let at = side.display();
        let stands = karo_base::poll::stands(&side);
        let recipe = format!(
            "builder-done:\n\t@echo ran >> {at}/count; touch {at}/began; until [ -e {at}/gate ] || ! {stands}; do sleep 0.05; done; echo handed in to the lane\n"
        );
        std::fs::write(side.join("rules.mk"), recipe).unwrap();
        Self {
            side,
            tree: w.tree.clone(),
            stand_in: Path::new(env!("CARGO_MANIFEST_DIR"))
                .join("../../../../scripts/gates/last-run.sh"),
        }
    }

    fn call(&self, script: &Path) -> Command {
        let mut c = Command::new("bash");
        c.arg(script)
            .args(["builder-done", "T=T01", "F=900", "MSG=a subject"])
            .current_dir(&self.tree)
            .env("MAKEFILES", self.side.join("rules.mk"))
            .env_remove("MAKEFLAGS")
            .env_remove("MAKELEVEL")
            .env_remove("GIT_DIR")
            .env_remove("GIT_WORK_TREE")
            .stdout(Stdio::piped());
        c
    }

    // The hand-in asked by `script` and its call killed once the recipe runs: whether it began.
    fn cut(&self, script: &Path) -> bool {
        let mut call = self.call(script).process_group(0).spawn().unwrap();
        let began =
            karo_base::poll::until(Duration::from_secs(30), Duration::from_millis(20), || {
                self.side.join("began").exists()
            });
        assert!(send(Target::Group(call.id()), SIGKILL));
        call.wait().unwrap();
        began
    }
}

// The hand-in asked, its call cut, the same words asked again. The hand-in's apply lays another version of the script in the tree, one that
// leaves out a name the first put in its words, so the first ask is by an older script, whose words hold a knob.
// Asserts CHECK_OUTLIVES_ITS_CALL.hand_in_followed.
#[test]
fn a_cut_hand_in_begun_by_an_older_script_answers_the_same_words_from_the_new_one() {
    let w = World::new("flow-cut-call-older");
    let asked = Asked::of(&w);
    let now = std::fs::read_to_string(&asked.stand_in).unwrap();
    let drops = "then asked_words \"$@\" | hand_words; else";
    assert!(now.contains(drops));
    let older = asked.side.join("older.sh");
    let then = now.replace(
        drops,
        "then asked_words \"$@\"; echo KARO_GATE_STARTED=1; else",
    );
    std::fs::write(&older, then).unwrap();
    let began = asked.cut(&older);
    let before = w.tip(STAGING);
    let said = w.hand_in();
    std::fs::write(asked.side.join("gate"), "").unwrap();
    let out = asked.call(&asked.stand_in).output().unwrap();
    assert!(began);
    handed(&said);
    assert_ne!(w.tip(STAGING), before);
    assert_eq!(
        String::from_utf8_lossy(&out.stdout),
        "handed in to the lane\n"
    );
    let count = std::fs::read_to_string(asked.side.join("count")).unwrap();
    assert_eq!((out.status.code(), count.as_str()), (Some(0), "ran\n"));
}
