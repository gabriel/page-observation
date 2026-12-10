# page-observation

Give an agent a compact view of a rendered web page, including the controls it can target and their observed state. The browser host supplies a JSON snapshot. This Rust library renders its nodes in order, with indentation for parent-child relationships.

```text
page "Checkout" [url="https://example.org/checkout"] [snapshot="checkout-42"]
  form "Checkout"
    textbox "Email address" [ref="e12"] [value=""] [state.required=true]
    checkbox "Select all items" [ref="e13"] [state.checked="mixed"]
    button "Place order" [ref="e14"] [state.disabled=true]
```

Here the agent can ask the host to fill the empty email field using snapshot `checkout-42` and reference `e12`. A fresh snapshot tells it whether “Place order” has become enabled. [Checkout JSON](tests/checkout.json) · [Snapshot format and host contract](docs/snapshot.md)

## Rust

From the repository root, read the checkout fixture, inspect the first node, and render the tree.

```rust
use page_observation::PageObservation;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let json = std::fs::read("tests/checkout.json")?;
    let page: PageObservation = serde_json::from_slice(&json)?;
    assert_eq!(page.nodes[0].role.value, "form");
    println!("{}", page.render_tree()?);
    Ok(())
}
```

## C and Swift

Build the static library with `cargo build --locked` and link it into the host. Include `page_observation.h` in C or import `CPageObservation` in Swift using the `include` directory as a module search path.

Call `page_observation_render_tree(json, length)` with up to 4 MiB of UTF-8 JSON. Read `result.len` bytes from `result.data`. Status `0` returns the tree, `1` reports an invalid input buffer, and `2` reports invalid snapshot data. Copy any bytes you need, then call `page_observation_result_free(result)` exactly once, including on error. [C header](include/page_observation.h) · [Swift example](tests/bridge.swift)

## Run the checks

```sh
cargo test --locked
cargo doc --locked --no-deps
```

On macOS, build and run the Swift example against the checkout fixture.

```sh
cargo build --locked
swiftc -I include tests/bridge.swift target/debug/libpage_observation.a -o target/bridge-test
target/bridge-test tests/checkout.json
```
