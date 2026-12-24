# Renderer contract

## CLI protocol

`email-ui render` reads one JSON request from stdin and writes one JSON result
to stdout. It has no configuration option or environment-variable interface,
and no credential, database, or network dependency. For build and invocation
commands, see [Build and render](../README.md#build-and-render).

Input has `schema_version` (`email-ui/render-request/v1`) and `document`.
[The checked request example](../examples/render-request.json) shows a summary;
[the rich document fixture](../tests/fixtures/rich-evening.json) shows cards,
stories, and schedules without the request envelope. Output has exactly
`schema_version` (`email-ui/render-result/v1`), `text`, and `html`.

## Document fields

Every field below is required unless explicitly optional. Textual leaves are
strings, including already-formatted dates and schedule day numbers. Every
object rejects unknown fields. `notice` and summary `action` default to `null`.
Schedule `images` and summary `links` default to empty arrays. Summary `lead`
and fact `detail` default to empty strings. No raw HTML or CSS input exists.

The document fields are `title`, `heading`, `preheader`, `header`, `footer`,
`sections`, and optional `notice`. `header` contains `edition` and `date`.
`notice`, when supplied, contains `label` and `text`.

Sections use the `kind` discriminator:

| Kind | Fields |
| --- | --- |
| `cards` | `heading`, `rows` of `{title, url, eyebrow}` |
| `stories` | `heading`, `rows` of `{title, url, eyebrow}` |
| `schedule` | `heading`, `groups` of `{heading, rows}` |
| `facts` | `heading`, `rows` of `{label, value}` with optional `detail` per row |
| `summary` | `heading`, optional `lead`, optional `action` of `{label, url}`, `lines` (strings), optional `links` of `{label, url}` |

Schedule rows contain `weekday`, `day`, `month`, `title`, `url`, `metadata`,
and optional `images` of `{url}`. Images are decorative: the fixed component
renders the first two with empty alternative text, matching the original
SiftWire component. All supplied image URLs are validated, including undisplayed
images. The two display slots impose no input-count limit.

Callers choose section/group order, omit unwanted sections and notices, and
format all counts, labels, dates, timezones, and metadata. The renderer neither
sorts nor infers domain rules. An explicitly supplied empty section remains
present. Empty headings, preheader, edition, date, notice and footer add no
visible placeholders.

## Structured digests

These two entries can appear together in `document.sections`.

```json
[
  {
    "kind": "summary",
    "heading": "Weekly offer",
    "lead": "$12 at the market",
    "action": {"label": "View offer", "url": "https://example.test/offer"},
    "lines": ["Pickup ends Friday."],
    "links": [{"label": "Store hours", "url": "https://example.test/hours"}]
  },
  {
    "kind": "facts",
    "heading": "In the box",
    "rows": [
      {"label": "Apples", "value": "2 lb", "detail": "Gala or Fuji"},
      {"label": "Pears", "value": "1 lb"}
    ]
  }
]
```

The summary places its lead and action before the paragraphs and references.
Use either field independently. A labelled action with a destination gets a
filled button. An empty URL gives a plain span. An action with an empty label
adds nothing in HTML or plain text, while its URL is still validated.
Paragraphs retain `white-space:pre-wrap`. Punctuation, numbers and link counts
never select a layout.

Facts pair a strong label with a tabular value. Either can stand alone.
A nonempty detail appears underneath or alone. A hairline separates adjacent
visible facts. An entirely empty fact contributes no text or divider.

## HTML presentation

The fluid, centered reading column uses presentation tables and a 680 px
Outlook wrapper. Inline styles supply the light palette. The dark media query
and Outlook `data-ogsc` and `data-ogsb` selectors share the dark palette.
Clients can override colors, fonts and image loading. The document contains
no scripts or remote fonts.

Serif headings mark the sections (italic by default; upright for summaries with
a labelled action). Releases use monospaced type, stories use serif, and both
place the source below the title inside one link when linked.
Long subjects and headings without issue metadata use a smaller masthead.
Through 600 px, issue metadata follows the deck, an action follows its lead,
and each schedule dateline and shared crest backing sit above the full-width
matchup. From 601 px these pairs sit side by side. Image-free events return
the crest space to the matchup. Inline styles keep the stacked layout when
a client discards the stylesheet.

The [release parity receipt](../receipts/standalone-parity.json) records
the current HTML and original plain-text hashes. The offline check also
verifies the historical SiftWire HTML and JSON files against the independent
[extraction receipt](../receipts/extraction.json).

## URLs and escaping

Nonempty links and all image URLs must be ordinary absolute HTTP(S) URLs with a
host, no credentials, whitespace, or control characters. Backslashes are
rejected in the scheme, authority, and path; they are allowed after the first
query (`?`) or fragment (`#`) delimiter, where they are URL data rather than
path separators. The renderer never fetches URLs. Empty links render as spans;
empty image URLs fail. Validated URL strings retain their original bytes before
HTML escaping, including query and fragment backslashes. HTML
text and attributes use the original SiftWire escaping (`&`, `<`, `>`, `"`, `'`).

## Output boundary

Both the library and the CLI refuse a result that Mailgate would reject, so
callers find out before saving it for delivery:

- `output_limit`: the compact JSON encoding of the result exceeds Mailgate's
  1 MiB request cap (1,048,576 bytes, `RENDER_OUTPUT_LIMIT_BYTES`). The error
  reports the encoded size.
- `empty_render_text`: the plain text is blank. The document `title` adds no
  plain text, so a title-only document needs other visible content.

A Mailgate request also carries a subject, an idempotency key, and JSON framing.
A result within those few hundred bytes of the cap can still be refused there, as
can a request whose encoder escapes non-ASCII characters.

## Input boundary and errors

The CLI retains the 1 MiB stdin tripwire inherited from Mailgate's request
reader for transport compatibility, using its own bounded reader. It reads at
most 1,048,577 bytes to detect overflow; exactly 1,048,576 bytes is accepted.
This preserves the prior ceiling rather than introducing a new content budget.
The synthetic input receipt is
[`receipts/render-input-size.json`](../receipts/render-input-size.json). There
are no additional field-length or row-count limits. Invalid JSON, unknown fields
or variants, wrong types, unsupported versions, and unsafe URLs return nonzero
with `email-ui/error/v1` JSON on stderr and no body on stdout. The error envelope
contains `schema_version` and `error`; `error` contains `code`, `path`, and
`message`. Diagnostics do not echo input values or unknown field names.

| Code | Meaning | Path |
| --- | --- | --- |
| `invalid_render_request` | Invalid JSON, fields, variants, or types | `$` |
| `unsupported_version` | Unsupported request schema version | `$` |
| `unsafe_render_url` | Invalid link or image URL | `$` |
| `empty_render_text` | Plain text is blank | `$` |
| `output_limit` | Encoded result exceeds Mailgate's request cap | `$` |
| `output_encoding` | Result could not be encoded for measurement | `$` |
| `input_limit` | Stdin exceeds the byte tripwire | `stdin request` |
| `input_io` | Stdin could not be read or measured | `stdin request` |
| `output_io` | Result could not be written or finished | `stdout` |

Output I/O failures can leave partial stdout. Command-line usage errors use
Clap's ordinary text diagnostics, not the JSON envelope. `--help` and `--version`
also use text output.

## Plain-text rules

Text preserves caller order and embedded line breaks. Nonempty document heading,
preheader, edition, and date each get a trailing newline, in that order. Each
section starts with a blank line. Empty ordinary text leaves add no line.

- Cards and stories emit the section heading, then each row's eyebrow and link.
- Schedules emit the section and group headings, then each row's
  `weekday day month` line (including its separating spaces), link, and metadata.
- Facts emit the heading, then each row as `label: value` when both strings
  are nonempty. A lone label or value gets its own line without a separator.
  Nonempty detail follows on its own line, even if both other fields are empty.
- Summaries emit the heading, lead, action, lines and links in order. An absent
  or empty-label action adds nothing. A labelled action follows the same link
  rule as a reference.
- Nonempty URLs emit `label: URL` plus a newline; empty URLs emit only a nonempty
  label. Row titles supply the label for row links.
- A supplied notice emits a blank line followed by `label · text` and a newline.
  A nonempty footer emits a blank line followed by the footer and a newline.

The HTML document title and decorative images add no plain text. No wrapping,
trimming, sorting, or invented labels occur.

## Rust API

The `email-ui` package exposes these task interfaces as `email_ui::render` and
`email_ui::render_json`:

```rust
pub fn render(document: &Document) -> Result<RenderResult, RenderError>;
pub fn render_json(input: &[u8]) -> Result<RenderResult, RenderError>;
```

`Document`, `Header`, `Section`, `Fact`, `Row`, `ScheduleGroup`, `ScheduleRow`, `Image`,
`Notice`, `Link`, `RenderRequest`, and `RenderResult` are public serde-derived
DTOs (data transfer objects). `Section` variants are `Cards`, `Stories`,
`Schedule`, `Facts`, and `Summary`. Rust callers must handle the new variant
in exhaustive matches and supply `lead: String` and `action: Option<Link>`
when constructing summaries. `RENDER_REQUEST_SCHEMA` and `RENDER_RESULT_SCHEMA`
identify the JSON protocols. Both entry points share URL validation and return
the same rendered bytes. `RenderError` contains only static diagnostics and the measured output size.
Both entry points enforce the [output boundary](#output-boundary); neither imposes
the CLI's input tripwire. See
[Integrate a caller](../README.md#integrate-a-caller) for dependencies, rebuilds,
and the requirement to preserve already-rendered delivery bodies.
