# Work on email-ui

This package owns offline email presentation only: the `email_ui` Rust library
and `email-ui render` CLI. Keep transport, credentials, configuration, persistence,
and caller policy outside it. Do not add raw HTML or CSS input.

## Preserve the contract

Read [docs/render.md](docs/render.md) before changing the document API or output.
Keep HTML bytes, inline styles, escaping, plain-text rules, URL validation, and
unknown-field rejection stable unless the owner approves a contract change.
Never infer structure from prose or the number of links. Keep the light
constants and `NIGHT` palette in `src/html/styles.rs` in sync. Never rerender
persisted delivery requests.

Preserve SiftWire's historical JSON and HTML fixtures and
`receipts/extraction.json`.

Errors must not echo document values or unknown field names. The CLI's inherited
1 MiB tripwire is measured in [the receipt](receipts/render-input-size.json).
Remeasure and update that receipt before changing its boundary; do not add
unmeasured field or row limits. The Rust library has no input ceiling. Both
interfaces reject output that Mailgate's request contract cannot accept.

## Validate and hand off

Use the exact toolchain and strict manifest lints. Run `./scripts/check.sh`
and `./scripts/check.sh msrv` before handoff. They cover only this package.
They require no frontend, database, real sends, private state, or installed
application changes. Report blocked gates. Follow the global checkpoint-review
procedure when review is approved. Local smoke tests cannot replace review.

Preserve the starting state and unrelated changes. Report paths, gates, review
status, commit status, and remaining risks. Do not commit, publish, push, create
remotes, or install the executable without explicit owner authorization.
Installation belongs to the application and is documented in README.md; do not
add a dotfiles installer. Public distribution requires separate owner approval.
