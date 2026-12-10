# Snapshot format and host contract

A snapshot describes one observation of a rendered page. The host chooses the capture scope and records what it can observe. The JSON is the data interface for software consumers. The indented tree is the reading view for the agent. [Complete checkout example](../tests/checkout.json)

## Page fields

Every page field is required.

| Field | JSON type | Meaning |
| --- | --- | --- |
| `version` | string | The format identifier `"2"`. |
| `snapshot_id` | string | A fresh, nonblank ID assigned by the host for this capture. |
| `url`, `title` | strings | The observed page URL and title. |
| `truncated` | boolean | Set to `true` if the host could capture only part of the requested scope. |
| `nodes` | array of nodes | Roots in capture order. An empty scope can have zero roots. |

## Node fields

Use the rendered accessibility hierarchy where available. Keep sibling order and put each node under its observed parent. Only `role` is required.

| Field | JSON type | Meaning |
| --- | --- | --- |
| `role` | string fact | Semantic role, e.g. `"button"`, `"textbox"`, or `"heading"`. |
| `name`, `description` | string facts | Accessible name and description. |
| `ref` | string | Nonblank host handle, unique across the entire snapshot. Supply it when the host can resolve the element. |
| `text` | string | Visible text. |
| `level` | unsigned 8-bit integer | Observed heading level. |
| `destination` | string | Link destination. |
| `value` | fact | Current control value, such as input text or a list of selected options. |
| `states` | object | Map of state names to observed facts, e.g. `disabled`, `required`, or `checked`. |
| `children` | array of nodes | Ordered child nodes. Defaults to an empty array. |

A fact has a `value` and a `source`. The source is one of `visible_text`, `html`, `aria`, or `accessibility`. Control values and states can be booleans, numbers, strings, or arrays of strings. For example, a partially selected checkbox can carry `"checked": {"value": "mixed", "source": "aria"}` inside `states`.

Omit unobserved properties. Use `false` for an observed false state and `""` for an observed empty input. A missing `disabled` state leaves the agent without evidence about whether the control is enabled.

## Element references and actions

1. Capture the page under a fresh `snapshot_id`. Keep a mapping from each issued `ref` to its live element.
2. Pass the snapshot to the reader. Rendering checks for a blank snapshot ID, blank references, and duplicate references across the tree.
3. When the agent requests an action, look up the pair `(snapshot_id, ref)` in the host. Reject a stale pair and verify the element currently supports the requested action.
4. Capture the result under a new ID. A host may reuse a short reference such as `e12` in another snapshot because the pair identifies the target.

## Rendered tree

The first line contains the page title, URL, and snapshot ID. A partial capture adds `[truncated=true]`. Each subsequent line represents one node, with two spaces per level. The renderer visits every supplied root and child. For a smaller response, the host can request a narrower capture scope.

A node line starts with its role and optional accessible name. Bracketed properties carry its reference, text, description, heading level, destination (shown as `url`), value, and observed states (shown as `state.<name>`). Property values use JSON literals so, for example, `false` and `"false"` remain distinct. Use the structured JSON to inspect fact sources.
