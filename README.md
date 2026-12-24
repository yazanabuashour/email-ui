# email-ui

Render fixed email components offline with the `email_ui` Rust library or
`email-ui render` CLI. This package owns HTML and plain text, not transport,
credentials, configuration, persistence, application policy, or domain formatting.
It never sends email or fetches URLs.

## Build and render

Install the toolchain pinned in `rust-toolchain.toml`, then run:

```sh
cargo build --locked --release
./target/release/email-ui render < examples/render-request.json
```

The CLI reads `email-ui/render-request/v1` JSON from stdin and writes
`email-ui/render-result/v1` JSON containing `text` and `html`. Keep output out of
logs because it contains message bodies. See [the renderer contract](docs/render.md)
for fields, validation, plain-text rules, and library entry points.

## Change and check the renderer

Read [the repository rules](AGENTS.md) and [the renderer contract](docs/render.md)
before changing output or the document API. The source follows the rendering path:

- `src/main.rs` owns CLI input, the byte tripwire, and output diagnostics.
- `src/lib.rs` exposes the library entry points and validates URLs.
- `src/document.rs` defines the document types and JSON decoding rules.
- `src/html.rs` frames the email. The modules in `src/html/` render entries,
  schedules, facts, summaries and shared styles. `src/text.rs` renders plain text.

With the pinned toolchain, Python 3.11+, and ShellCheck installed, run:

```sh
./scripts/check.sh
./scripts/check.sh msrv
```

The gate checks shell syntax, ShellCheck, formatting, strict Clippy lints, tests,
Rust documentation, release build, executable version, offline render parity,
and the input-size receipt. It touches only this package: no frontend, database,
private state, installed executable, or network service. Cargo may need registry
access to obtain locked dependencies on the first build; rendering is offline.
The second command checks all targets offline with the minimum supported Rust
version from `Cargo.toml`. Install that toolchain and cache the locked
dependencies first. Generated Rust API documentation is in `target/doc/email_ui/index.html`.

Keep the independent regression oracles intact:

- `scripts/check-offline.py` verifies the frozen SiftWire document and original
  HTML against [the extraction receipt](receipts/extraction.json). Preserve those
  files and the historical source hashes.
- [The release parity receipt](receipts/standalone-parity.json) pins the exact
  v0.2.0 HTML and the original plain text for both public inputs. The offline
  check compares UTF-8 byte counts and SHA-256 hashes without normalizing output.
- [The input-size receipt](receipts/render-input-size.json) records the inherited
  1 MiB stdin tripwire and synthetic request measurements. Remeasure before
  changing the boundary; it is not an ordinary content budget. The library has
  no input ceiling, and neither interface adds field-length or row-count limits.
  Both reject blank plain text and output above Mailgate's 1 MiB request cap.

## Integrate a caller

Upgrade the renderer before sending `facts`, `summary.lead`, or `summary.action`,
and stop sending those fields before downgrading to 0.1.1; earlier v1 readers
reject unknown fields and section kinds. Empty defaults are omitted on
serialization, so unchanged summaries stay compatible with 0.1.1. Rust consumers
constructing `Section::Summary` can use `lead: String::new()` and `action: None`
for existing content, and exhaustive matches must handle `Section::Facts`.

Use `email-ui = { path = "../email-ui", default-features = false }` for local Rust
integration (disabling default features omits the CLI `clap` dependency), adjusting
the path relative to the caller's manifest. For a deployable cross-repository build,
pin the reviewed public Git revision and refresh the consumer lockfile. Do not
ship a developer-specific absolute path. Public repository creation, publication,
and pushing require explicit owner approval. Registry publication is disabled
with `publish = false`.

Callers own subjects and delivery requests. The document's `title` is an HTML
title, not a transport subject. Persist rendered bodies before the first send
and reuse those exact bytes for retries and reconciliation. A renderer upgrade
must never rewrite already-persisted send requests. Mailgate remains a separate
transport; building or checking this package needs no Mailgate checkout.

## Install the executable yourself

Installation belongs to this application, not a dotfiles installer. After
review and checks, run these commands from this repository only when you
explicitly intend to replace the installed executable:

```sh
cargo build --locked --release
(
  set -eu
  destination="$HOME/.local/bin"
  mkdir -p "$destination"
  temporary="$(mktemp "$destination/.email-ui.XXXXXXXX")"
  trap 'rm -f -- "$temporary"' EXIT
  install -m 0755 target/release/email-ui "$temporary"
  mv -fT -- "$temporary" "$destination/email-ui"
)
"$HOME/.local/bin/email-ui" --version
```

The temporary file and destination share a directory, so the final rename is
atomic. Put `$HOME/.local/bin` on your `PATH`. Installing the executable updates
callers of `email-ui render`; Rust consumers must rebuild their own application.
