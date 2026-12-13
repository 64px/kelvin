use super::*;

fn summary(texts: &[&str]) -> Inspection {
    Inspection {
        title: "Compare Symbol with Library".to_owned(),
        pages: vec![InspectPage {
            title: "Summary".to_owned(),
            blocks: texts.iter().map(|text| Block::Text(text.to_string())).collect(),
            layers: Vec::new(),
        }],
        page: 0,
        layer: 0,
        marker: None,
        visual: None,
    }
}

#[test]
fn the_compare_verdict_reads_identical_when_the_summary_found_no_differences() {
    let report = summary(&["No relevant differences detected."]);
    assert!(report.compare_identical());
    assert_eq!(report.compare_verdict().as_deref(), Some("Identical \u{2014} 0 differences"));
}

#[test]
fn the_compare_verdict_counts_the_differing_lines_the_summary_listed() {
    let report = summary(&["Pin 1 differs: Pin 1.", "Field Value differs: Field Value '10u' ; Field Value '100u'."]);
    assert!(!report.compare_identical());
    assert_eq!(report.compare_verdict().as_deref(), Some("2 differences"));
}

#[test]
fn the_blend_never_leaves_board_and_library_both_at_full_opacity() {
    assert_eq!(forced_transparency(0), [0, 100]);
    assert_eq!(forced_transparency(25), [10, 60]);
    assert_eq!(forced_transparency(50), [20, 20]);
    assert_eq!(forced_transparency(75), [60, 10]);
    assert_eq!(forced_transparency(100), [100, 0]);
    for blend in 0..=100u8 {
        let [board, library] = forced_transparency(blend);
        assert!(board > 0 || library > 0, "blend {blend} leaves both footprints fully opaque");
    }
}
