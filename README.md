# page-observation

Rust library for reading host-captured web pages as structured JSON and rendering a compact accessibility tree for an agent. A checkout snapshot renders like this:

```text
page "Checkout" [url="https://example.org/checkout"] [snapshot="checkout-42"]
  form "Checkout"
    textbox "Email address" [ref="e12"] [value=""] [state.required=true]
    checkbox "Select all items" [ref="e13"] [state.checked="mixed"]
    button "Place order" [ref="e14"] [state.disabled=true]
```

## Reading a snapshot

```rust
use page_observation::{PageObservation, agent_tree};

let page: PageObservation = serde_json::from_str(json)?;
let tree = agent_tree(&page)?;
```

Version 2 JSON carries a page title, URL, snapshot ID, capture truncation flag, and ordered root nodes. Each node has a role and can carry a computed accessible name, description, visible text, heading level, link destination, control value, states, reference, and ordered children. Roles, names, descriptions, values, and states carry their sources in JSON. Values and states support booleans, numbers, strings, and lists of strings. Omit unobserved properties. An observed empty string, false, or mixed checkbox state is meaningful. See [the checkout fixture](tests/checkout.json) for the complete wire format.

## Browser host contract

The host captures the rendered page, including accessible roles, computed names, hierarchy, and current control state. It chooses the capture scope and sets `truncated` when coverage is incomplete. The reader displays that flag and renders every supplied node. Capture a relevant subtree for a smaller response.

The host assigns a fresh, nonempty `snapshot_id` per observation and a unique, nonempty `ref` to each node it can resolve to a live element. An agent passes the snapshot ID and reference back together. The host must reject stale pairs, verify the target supports the requested action, and capture the resulting page state. For example, after filling `("checkout-42", "e12")`, read a fresh snapshot to check whether “Place order” is enabled. Capture, element lookup, and action execution belong to the browser host.

## Migration from Markdown

Use `agent_tree(&page)?` in place of `semantic_markdown(&page)`. The C and Swift entry point `page_observation_read` now returns length-delimited UTF-8 tree text on success with the same allocation and status conventions. Both entry points report invalid snapshot references as errors.

Existing [version 1 snapshots](tests/shop.json) still deserialize. The reader renders content blocks followed by controls in their supplied order, preserving context, destinations, and observed states. Version 1 supplies no live references or parent-child relationships. Hosts can adopt version 2 when they capture that information.

## Checks

```sh
cargo test --locked
cargo build --locked
swiftc -I include tests/bridge.swift target/debug/libpage_observation.a -o target/bridge-test
target/bridge-test tests/checkout.json
```
