# page-observation

Rust library for reading structured observations of rendered web pages.

Deserialize a version 1 snapshot into `PageObservation` and call
`semantic_markdown(&page)`. The reader produces a bounded overview with
headings, context and links. The structured snapshot retains control names,
roles, observed states and their sources. Hosts supply the capture and set
`truncated` when coverage is incomplete. See [the example snapshot](tests/shop.json).

Run `cargo test --locked` for the Rust test. For a Swift smoke test on macOS:

```sh
cargo build --locked
swiftc -I include tests/bridge.swift target/debug/libpage_observation.a -o target/bridge-test
target/bridge-test tests/shop.json
```
