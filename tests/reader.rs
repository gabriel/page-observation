use page_observation::{PageObservation, semantic_markdown};

#[test]
fn reading_a_shop_keeps_identical_stock_labels_with_their_products() {
    let page: PageObservation = serde_json::from_str(include_str!("shop.json")).unwrap();
    let markdown = semantic_markdown(&page);
    assert!(markdown.contains("Available\n\nContext: Blue jacket"));
    assert!(markdown.contains("Available\n\nContext: Red jacket"));
    assert!(markdown.contains("[Size guide](<https://example.org/sizes>)"));
}
