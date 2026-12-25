# email-ui project rules

- Render email offline, nothing else: no transport, credentials, configuration,
  persistence, caller policy, or raw HTML/CSS input. Never infer structure from
  prose or link counts.
- Read [docs/render.md](docs/render.md) before changing the document API or
  output. Callers pin and store rendered bytes, so change them only when the
  task calls for it.
- Never edit the SiftWire fixtures or `receipts/extraction.json` to pass a
  check. Update `receipts/standalone-parity.json` only for an intended output
  change.
- Change light colors and their `NIGHT` counterparts together in
  `src/html/styles.rs`.
- Run `./scripts/check.sh`, plus `./scripts/check.sh msrv` and `cargo audit`
  when dependencies or Rust syntax/APIs change.
