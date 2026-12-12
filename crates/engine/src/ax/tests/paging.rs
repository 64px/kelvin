use super::*;

fn refs(found: &Found) -> Vec<String> {
    found
        .rows
        .iter()
        .filter_map(|row| row.0.iter().find(|(name, _)| *name == "ref"))
        .filter_map(|(_, cell)| match cell {
            Cell::Text(text) => Some(text.clone()),
            _ => None,
        })
        .collect()
}

#[test]
fn a_page_two_of_find_has_the_rows_after_page_one_and_nothing_twice() {
    let engine = Engine::open(&copied("pic_programmer", "pic_programmer")).unwrap();
    let ax = engine.ax();
    let unpaged = refs(
        &ax.find(&Query { kind: Some(Kind::Part), limit: Some(10_000), ..Query::default() })
            .unwrap(),
    );
    assert!(unpaged.len() > 50, "{} parts", unpaged.len());
    for limit in [1, 7, 50] {
        let mut joined = Vec::new();
        let mut from = 0;
        loop {
            let page = ax
                .find(&Query { kind: Some(Kind::Part), limit: Some(limit), from: Some(from), ..Query::default() })
                .unwrap();
            assert_eq!(page.matches, unpaged.len());
            joined.extend(refs(&page));
            match page.next_from {
                Some(next) => from = Some(next).filter(|next| *next > from).expect("a page moves on"),
                None => break,
            }
        }
        assert_eq!(joined, unpaged, "limit {limit}");
    }
    let page = ax
        .find(&Query { kind: Some(Kind::Part), limit: Some(7), from: Some(7), ..Query::default() })
        .unwrap();
    assert_eq!(refs(&page), unpaged[7..14].to_vec());
}

#[test]
fn a_check_page_two_continues_the_numbered_violations() {
    let engine = Engine::open(&qa("severities")).unwrap();
    let ax = engine.ax();
    let whole = ax.check(&CheckArgs { per_rule: Some(usize::MAX), ..CheckArgs::default() }).unwrap().run();
    let all: Vec<usize> = whole.rules.iter().flat_map(|group| group.violations.iter().map(|spot| spot.n)).collect();
    assert!(all.len() > 2, "{all:?}");
    assert_eq!(all, (1..=all.len()).collect::<Vec<_>>());
    let mut joined = Vec::new();
    let mut from = 0;
    loop {
        let page = ax
            .check(&CheckArgs { from: Some(from), per_rule: Some(2), ..CheckArgs::default() })
            .unwrap()
            .run();
        assert_eq!(page.errors + page.warnings, all.len());
        joined.extend(page.rules.iter().flat_map(|group| group.violations.iter().map(|spot| spot.n)));
        match page.next_from {
            Some(next) => from = Some(next).filter(|next| *next > from).expect("a page moves on"),
            None => break,
        }
    }
    assert_eq!(joined, all);
}

#[test]
fn stickhub_find_preserves_all_94_references_across_projected_pages() {
    let engine = Engine::open(&copied("stickhub", "StickHub")).unwrap();
    let expected: Vec<_> = engine.design().board.as_ref().unwrap().1.footprints.iter().map(|part| part.reference().to_owned()).collect();
    assert_eq!(expected.len(), 94);
    assert_eq!(expected.iter().filter(|name| name.starts_with(['C', 'D'])).count(), 63);
    let ax = engine.ax();
    for from in (0..100).step_by(10) {
        let page = ax.find(&Query { fields: vec!["ref".into()], from: Some(from), limit: Some(10), ..Query::default() }).unwrap();
        let end = (from + 10).min(94);
        assert_eq!(page.matches, 94);
        assert_eq!(page.next_from, (end < 94).then_some(end));
        assert_eq!(refs(&page), expected[from..end]);
    }
}
