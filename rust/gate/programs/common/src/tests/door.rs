// The refusal of an operation at a program's door.

use karo_gate_core::Reply;

// The program's own door, run as a program whose tree no make stands in: an operation is refused before its verb runs, and a question
// of the same verb reaches it.
// Asserts EVERYTHING_RUNS_THROUGH_MAKE.run_under_make.
#[test]
fn an_operation_outside_make_is_refused_before_its_verb_runs() {
    const CHILD: &str = "KARO_GATE_PROGRAM_DOOR_CHILD";
    let own = "tests::door::an_operation_outside_make_is_refused_before_its_verb_runs";
    let ran = |line: &str| {
        let args: Vec<std::ffi::OsString> = line.split(' ').map(Into::into).collect();
        let answered = |_: &[String]| {
            Some(Reply {
                stdout: "ran".to_owned(),
                stderr: String::new(),
                code: 0,
            })
        };
        crate::cli_os("p", &args, &answered)
    };
    if std::env::var_os(CHILD).is_some() {
        let said = ran("pool-pause");
        assert_eq!((said.stdout.as_str(), said.code), ("", 2));
        assert!(said.stderr.contains("make pool-pause"));
        assert_eq!(ran("tick --resolve 498").stdout, "ran");
        return;
    }
    let mut child = std::process::Command::new(std::env::current_exe().unwrap());
    child
        .args(["--exact", own])
        .env(CHILD, "1")
        .env("KARO_GATE_TREE", "/no/such/repo");
    let out = karo_gate_core::spawn::output(&mut child).unwrap();
    let said = String::from_utf8_lossy(&out.stdout);
    assert!(out.status.success() && said.contains("1 passed"), "{said}");
}
