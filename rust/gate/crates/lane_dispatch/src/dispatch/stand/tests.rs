// The stand's shell reads the fixtures' forms as the real `sh` does, and its processes stand, take a signal and end as a real agent's
// would.

use std::path::Path;
use std::process::Command;

use l7r_base::signal::{Target, SIGKILL, SIGTERM};

use super::{lives, proc, repo, signalled};
use crate::dispatch::builder::descendants;
use crate::dispatch::{start, stderr_of};

// Each script's exit, output and errors, by the real `sh` and by the stand's.
#[test]
fn the_fixtures_forms_are_read_as_the_real_sh_reads_them() {
    let scripts = [
        "echo \"started $M in $PWD: $(cat)\"",
        "printf 'A %s\\n\\tB \\\\\\n' x; exit 2",
        "printf '%s\\n' \"$@\" END",
        "printf 'x' > f; echo y >> f; cat f; touch g; cp f h; cat h g",
        "[ \"$M\" = m ] || exit 2; [ -z \"$NONE\" ] && echo \"${NONE-unset} $1's\" | true",
        "[ \"$M\" != m ] || exit 4",
        "case \"$2\" in b\\ c*) echo one; exit 3;; *) echo two;; esac",
        "case \"$*\" in *'--x'*) echo no;; 'a b'*|z) echo yes;; esac # said",
        "case q in r) echo no;; esac; echo after",
        "false && echo no; true || echo no; : && echo \"\\$ \\\"q\\\" \\w\" \\*",
        "echo why >&2; echo gone 2>/dev/null; echo lost >/dev/null",
        "sh -c 'echo \"$0 $1\"' p \"$1\"; exec sh -c \"echo in; exit 5\"; echo never",
        "cat none 2>/dev/null; exit 6",
        "wc -c",
        "make builder-none T=1",
        "echo 'echo \"$1 ${M-unset} ${N-unset}\"' > f; env -u M -u N sh f a",
    ];
    for script in scripts.map(|s| s.replace(" | true", "")) {
        let ask = |stands: bool| {
            let (stand, _) = repo("stand-sh");
            let mut c = Command::new("sh");
            c.args(["-c", &script, "sh", "a", "b c"]).env("M", "m");
            c.env_remove("NONE").current_dir(stand.path());
            // what the run's own make passes down, and its language, change what a make under it says
            for k in ["MAKEFLAGS", "MAKELEVEL", "MFLAGS"] {
                c.env_remove(k);
            }
            c.env("LC_ALL", "C");
            if !stands {
                l7r_base::spawn::answering(None);
            }
            let o = l7r_base::spawn::fed_bytes(&mut c, b"in\n".to_vec()).unwrap();
            let text = |b: &[u8]| {
                String::from_utf8_lossy(b).replace(&stand.path().display().to_string(), "<dir>")
            };
            (o.status.code(), text(&o.stdout), text(&o.stderr))
        };
        assert_eq!(ask(true), ask(false), "{script}");
    }
}

#[test]
#[should_panic(expected = "the stand's shell does not know rm -r x")]
fn a_command_the_shell_does_not_know_stops_the_test() {
    let (t, _) = repo("stand-unknown");
    let _ = l7r_base::spawn::output(
        Command::new("sh")
            .args(["-c", "rm -r x"])
            .current_dir(t.path()),
    );
}

#[test]
fn an_agent_stands_until_it_is_signalled_and_its_output_is_there_at_once() {
    let (t, common) = repo("stand-agent");
    let run = |script: &str| start(&common, "lane-9", &["sh", "-c", script].map(str::to_owned));
    let said = run("echo out; echo err >&2").unwrap();
    assert_eq!(std::fs::read_to_string(&said.log).unwrap(), "out\n");
    assert_eq!(
        std::fs::read_to_string(stderr_of(&said.log)).unwrap(),
        "err\n"
    );
    let alive = |pid: u32| lives(pid, "lane-9");
    assert!(!alive(said.pid));
    // a parent that waits ends with its child, and a signal to its group reaches both
    let parent = run("sleep 30 & wait").unwrap().pid;
    let [child] = descendants(&t.proc(), parent)[..] else {
        panic!("one child")
    };
    assert!(alive(parent) && alive(child));
    assert!(signalled(&[Target::Process(child)], SIGTERM));
    assert!(!alive(parent) && !alive(child));
    let deaf = run("trap '' TERM; exec sleep 30").unwrap().pid;
    assert!(signalled(&[Target::Group(deaf)], SIGTERM));
    assert!(alive(deaf));
    assert!(signalled(&[Target::Group(deaf)], SIGKILL));
    assert!(!alive(deaf));
    let gone = start(&common, "lane-9", &["/no/such/claude".to_owned()]);
    assert_eq!(gone, None);
    // on another thread it stands only where it is shared, and with none in force the kernel's own are read
    let (shared, own) = (t.sharing(), t.proc());
    std::thread::scope(|s| {
        s.spawn(|| assert_eq!(proc(), None));
        s.spawn(move || {
            shared();
            assert_eq!(proc(), Some(own));
        });
    });
    drop(t);
    assert_eq!(crate::dispatch::proc(), Path::new("/proc"));
    assert!(!signalled(&[], SIGTERM));
}
