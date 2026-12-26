use serde_json::json;

use super::*;

// A line of the second `t`, named `id`, with a text of `long` letters.
fn line(t: usize, id: &str, long: usize) -> Event {
    let at = format!(
        "2026-12-23T{:02}:{:02}:{:02}Z",
        t / 3600,
        t / 60 % 60,
        t % 60
    );
    json!({"t": at, "id": id, "why": "x".repeat(long)})
        .as_object()
        .unwrap()
        .clone()
        .into()
}

fn stored(lists: &[&[Event]]) -> (Stored, Vec<Stretch>) {
    let mut w = Writing::new().unwrap();
    let at = lists.iter().map(|l| w.put(l).unwrap()).collect();
    (w.done().unwrap(), at)
}

// Red if a line were lost, cut or read twice where a block of the file ends, or one longer than a block.
#[test]
fn lines_read_back_are_the_lines_written() {
    let mut lines: Vec<Event> = (0..3_000)
        .map(|i| line(i, &format!("i{i}"), i % 90))
        .collect();
    lines.insert(1_500, line(1_500, "long", BLOCK * 2 + 7));
    lines.push(Event::default());
    let (file, _) = stored(&[&lines]);
    for _ in 0..2 {
        assert!(Lines::from(&file)
            .each()
            .map(Cow::into_owned)
            .eq(lines.iter().cloned()));
    }
    assert!(Lines::from(&lines)
        .each()
        .eq(Lines::from(&lines[..]).each()));
    assert_eq!(file.whole(), Ok(()));
    assert_eq!(Lines::from(&stored(&[]).0).each().count(), 0);
    assert_eq!(Lines::from(&[]).each().count(), 0);
}

// Red if the merge gave two lines of one time in another order than the stable sort of the lists one after another.
#[test]
fn stretches_merge_as_a_stable_sort_orders_them() {
    let list = |name: &str, times: &[usize]| -> Vec<Event> {
        let of = |(i, t): (usize, &usize)| line(*t, &format!("{name}{i}"), 0);
        times.iter().enumerate().map(of).collect()
    };
    let lists = [
        list("a", &[1, 5, 5, 9]),
        list("none", &[]),
        list("b", &[0, 5, 5, 5, 12]),
        list("c", &[5, 9]),
    ];
    let (file, at) = stored(&lists.each_ref().map(Vec::as_slice));
    let mut sorted = lists.concat();
    sorted.sort_by(|a, b| t_of(a).unwrap().total_cmp(&t_of(b).unwrap()));
    assert!(file.merged(&at).eq(sorted));
    assert!(file.stretch(at[2]).eq(lists[2].clone()));
    assert_eq!(file.merged(&[]).count(), 0);
}

// Red if a file that lost its end read as a shorter one, and the report as one of fewer lines.
#[test]
fn a_file_cut_short_is_an_error() {
    let lines: Vec<Event> = (0..2_000).map(|i| line(i, "i", 40)).collect();
    let (file, _) = stored(&[&lines]);
    file.file.set_len(file.end - 1).unwrap();
    assert!(Lines::from(&file).each().count() < lines.len());
    let said = file.whole().unwrap_err();
    let what = "OSError: the report's own file of lines";
    assert_eq!(&said[..what.len()], what);
}
