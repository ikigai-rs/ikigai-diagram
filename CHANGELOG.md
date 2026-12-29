# Changelog

## Unreleased

- Boxes link to the resources they name, at addresses the host supplies (ledger #5395):
  `links=` on every picture, `[{"name": …, "href": …}]`, and `render_linked_in` /
  `render_with_state_linked_in` with `links::Links`. Only `http`, `https` and `urn` addresses
  are accepted; anything else refuses the table. With links the drawing is a `role="group"`
  of named links (focus ring in the text color) and its drawn text is `aria-hidden`; with
  none, the picture is unchanged byte for byte.

## 0.6.1

- Draw swappable spaces with their own label, title, and summary count.
- Enable getrandom 0.4's `wasm_js` feature for wasm32 builds with oxrdf 0.3.6 or later.

Upgrade: ikigai-core 0.5.11 is the new minimum; no persisted data changes.

## 0.6.0

- Moved to ikigai-core 0.5.7, which enables clean reuse by default.
