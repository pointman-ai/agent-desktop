fn listed(candidates: &[&'static str], takes_rows: bool) -> Vec<&'static str> {
    super::listed_or_all(
        candidates.to_vec(),
        takes_rows,
        false,
        |candidate| *candidate == "row",
        |candidate| *candidate == "section",
    )
}

#[test]
fn a_collection_is_asked_for_the_item_its_section_lists_and_nothing_inside_it() {
    assert_eq!(listed(&["image", "item", "section"], false), ["item"]);
    assert_eq!(
        listed(&["label", "image", "item", "section"], false),
        ["item"]
    );
    assert_eq!(listed(&["item", "section"], false), ["item"]);
    assert_eq!(listed(&["section"], false), ["section"]);
    assert_eq!(listed(&["image", "item"], false), ["image", "item"]);
}

#[test]
fn a_table_is_asked_for_the_row_and_never_for_the_text_or_the_cell_in_it() {
    assert_eq!(listed(&["text", "cell", "row"], true), ["row"]);
    assert_eq!(listed(&["row", "outer"], true), ["row"]);
    assert_eq!(listed(&["text", "cell"], true), ["text", "cell"]);
    assert_eq!(
        listed(&["text", "cell", "row"], false),
        ["text", "cell", "row"]
    );
}

#[test]
fn a_browser_column_is_asked_for_the_item_it_lists() {
    let column = |candidates: &[&'static str]| {
        super::listed_or_all(candidates.to_vec(), false, true, |_| false, |_| false)
    };
    assert_eq!(column(&["text", "item"]), ["item"]);
    assert_eq!(column(&["item"]), ["item"]);
    assert!(column(&[]).is_empty());
}
