use super::*;

// Would catch: a bug said to have happened with no day, one that never did given one, a word that is none of the five, and a cause lost.
// Asserts TASK_IS_ITS_OWN_FILE.severity_said.
#[test]
fn the_word_is_read_with_its_day_and_its_cause() {
    for (severity, word, says) in ALL {
        let happened = severity != Severity::Theoretical;
        let with_day = format!("{word} 2026-12-28");
        assert_eq!(read(word).is_ok(), !happened, "{word}");
        assert_eq!(read(&with_day).is_ok(), happened, "{word}");
        let value = if happened { with_day.as_str() } else { word };
        let said = read(&format!(" {value} by 468 T63")).unwrap();
        assert_eq!((said.severity, said.value.as_str()), (severity, value));
        assert_eq!(said.cause.as_deref(), Some("468 T63"));
        assert_eq!(read(value).unwrap().cause, None);
        assert!(read("1").unwrap_err().contains(&format!("{word} ({says})")));
    }
    for wrong in [
        "",
        "yes",
        "bad 2026-12-28",
        "major yesterday",
        "major 2026/12/28",
        "major 2026-12-28 twice",
        PLACE,
    ] {
        assert!(read(wrong).is_err(), "{wrong}");
    }
}

// Asserts TASK_IS_ITS_OWN_FILE.severity_said.
#[test]
fn a_line_s_severity_is_its_tag_s_first_word() {
    let line = "[bugfix] [severity: critical 2026-12-28] x";
    assert_eq!(of(line), Some(Severity::Critical));
    assert_eq!(of("[severity: theoretical] x"), Some(Severity::Theoretical));
    for none in ["[bugfix] x", "[severity: ] x", "[severity: bad] x"] {
        assert_eq!(of(none), None, "{none}");
    }
}
