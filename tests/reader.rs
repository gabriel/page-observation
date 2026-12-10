use page_observation::PageObservation;
use serde_json::{Value, json};

fn checkout() -> Value {
    serde_json::from_str(include_str!("checkout.json")).unwrap()
}

fn render(snapshot: Value) -> Result<String, &'static str> {
    serde_json::from_value::<PageObservation>(snapshot)
        .unwrap()
        .render_tree()
}

#[test]
fn checkout_preserves_order_hierarchy_and_observed_control_properties() {
    let snapshot = checkout();
    let page: PageObservation = serde_json::from_value(snapshot.clone()).unwrap();
    assert_eq!(serde_json::to_value(&page).unwrap(), snapshot);
    assert_eq!(
        page.render_tree().unwrap(),
        r#"page "Checkout" [url="https://example.org/checkout"] [snapshot="checkout-42"]
  form "Checkout"
    textbox "Email address" [ref="e12"] [value=""] [state.required=true]
    checkbox "Select all items" [ref="e13"] [state.checked="mixed"]
    button "Place order" [ref="e14"] [state.disabled=true]"#
    );
}

#[test]
fn the_wire_version_is_required_and_must_be_supported() {
    let mut snapshot = checkout();
    for version in [json!("1"), json!("3"), json!(2)] {
        snapshot["version"] = version;
        assert!(serde_json::from_value::<PageObservation>(snapshot.clone()).is_err());
    }
    snapshot.as_object_mut().unwrap().remove("version");
    assert!(serde_json::from_value::<PageObservation>(snapshot).is_err());
}

#[test]
fn empty_or_ambiguous_references_fail() {
    for id in ["", " ", "e13"] {
        let mut snapshot = checkout();
        snapshot["nodes"][0]["ref"] = json!(id);
        assert!(render(snapshot).is_err());
    }
    let mut snapshot = checkout();
    snapshot["snapshot_id"] = json!(" ");
    assert!(render(snapshot).is_err());
}

#[test]
fn typed_values_text_and_incomplete_coverage_stay_visible() {
    let mut snapshot = checkout();
    snapshot["truncated"] = json!(true);
    let node = &mut snapshot["nodes"][0]["children"][0];
    node["text"] = json!("Line one\nLine two");
    node["description"] = json!({"value": "Use both", "source": "accessibility"});
    node["value"] = json!({"value": ["a", "b"], "source": "html"});
    node["states"] = json!({"items": {"value": 2, "source": "aria"}});
    let tree = render(snapshot).unwrap();
    assert!(tree.contains("[truncated=true]"));
    assert!(tree.contains(
        r#"[text="Line one\nLine two"] [description="Use both"] [value=["a","b"]] [state.items=2]"#
    ));
}
