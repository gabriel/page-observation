use page_observation::{PageObservation, agent_tree};
use serde_json::{Value, json};

fn checkout() -> Value {
    serde_json::from_str(include_str!("checkout.json")).unwrap()
}

fn render(snapshot: Value) -> Result<String, &'static str> {
    agent_tree(&serde_json::from_value(snapshot).unwrap())
}

#[test]
fn checkout_preserves_order_hierarchy_and_observed_control_properties() {
    let snapshot = checkout();
    let page: PageObservation = serde_json::from_value(snapshot.clone()).unwrap();
    assert_eq!(serde_json::to_value(&page).unwrap(), snapshot);
    assert_eq!(
        agent_tree(&page).unwrap(),
        r#"page "Checkout" [url="https://example.org/checkout"] [snapshot="checkout-42"]
  form "Checkout"
    textbox "Email address" [ref="e12"] [value=""] [state.required=true]
    checkbox "Select all items" [ref="e13"] [state.checked="mixed"]
    button "Place order" [ref="e14"] [state.disabled=true]"#
    );
}

#[test]
fn legacy_content_and_destinationless_controls_survive() {
    let mut shop: Value = serde_json::from_str(include_str!("shop.json")).unwrap();
    shop["controls"].as_array_mut().unwrap().push(json!({
        "role": {"value": "button", "source": "html"},
        "name": {"value": "Buy", "source": "visible_text"},
        "context": "Blue jacket",
        "states": {"disabled": {"value": false, "source": "html"}}
    }));
    let tree = render(shop).unwrap();
    assert!(tree.contains(r#"paragraph [text="Available"] [context="Blue jacket"]"#));
    assert!(tree.contains(r#"paragraph [text="Available"] [context="Red jacket"]"#));
    assert!(tree.contains(r#"link "Size guide" [url="https://example.org/sizes"]"#));
    assert!(tree.contains(r#"button "Buy" [context="Blue jacket"] [state.disabled=false]"#));
    assert!(!tree.contains("[ref="));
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
