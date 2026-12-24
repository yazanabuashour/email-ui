//! Offline, fixed email components. Callers own notification policy and metadata.
//!
//! Render a typed document with [`render`], or decode a versioned JSON request
//! with [`render_json`]. Both return the same HTML and plain text and validate
//! URLs without fetching them. Both reject results that Mailgate cannot send:
//! blank plain text, or output above [`RENDER_OUTPUT_LIMIT_BYTES`]. Neither
//! applies the CLI's input limit.
//!
//! ```
//! use email_ui::{Document, Header, render};
//!
//! # fn main() -> Result<(), email_ui::RenderError> {
//! let document = Document {
//!     title: "Example alert".to_owned(),
//!     heading: "Example automation".to_owned(),
//!     preheader: "A check needs attention.".to_owned(),
//!     header: Header {
//!         edition: "Alert".to_owned(),
//!         date: String::new(),
//!     },
//!     footer: String::new(),
//!     sections: Vec::new(),
//!     notice: None,
//! };
//! let result = render(&document)?;
//! assert_eq!(result.text, "Example automation\nA check needs attention.\nAlert\n");
//! # Ok(())
//! # }
//! ```
mod document;
mod html;
mod text;

pub use document::{
    Document, Fact, Header, Image, Link, Notice, Row, ScheduleGroup, ScheduleRow, Section,
};

use serde::{Deserialize, Serialize};
use url::Url;

pub const RENDER_REQUEST_SCHEMA: &str = "email-ui/render-request/v1";
pub const RENDER_RESULT_SCHEMA: &str = "email-ui/render-result/v1";
/// Mailgate's request cap, applied to the compact JSON encoding of [`RenderResult`].
pub const RENDER_OUTPUT_LIMIT_BYTES: usize = 1_048_576;

#[derive(Clone, Debug, Deserialize, Serialize, PartialEq, Eq)]
#[serde(deny_unknown_fields)]
pub struct RenderRequest {
    pub schema_version: String,
    pub document: Document,
}

#[derive(Clone, Debug, Deserialize, Serialize, PartialEq, Eq)]
#[serde(deny_unknown_fields)]
pub struct RenderResult {
    pub schema_version: String,
    pub text: String,
    pub html: String,
}

#[derive(Clone, Copy, Debug, thiserror::Error, PartialEq, Eq)]
pub enum RenderError {
    #[error("render request must be valid JSON with only the documented fields and types")]
    InvalidRequest,
    #[error("supported render schema is email-ui/render-request/v1")]
    UnsupportedVersion,
    #[error(
        "render links and images must use ordinary HTTP(S) URLs without credentials or whitespace"
    )]
    UnsafeUrl,
    #[error("rendered plain text is blank; supply visible content besides the document title")]
    EmptyText,
    #[error(
        "resource=render output configured_limit={RENDER_OUTPUT_LIMIT_BYTES} requested={requested}"
    )]
    OutputLimit { requested: usize },
    #[error("render result could not be encoded for measurement")]
    OutputEncoding,
}

impl RenderError {
    #[must_use]
    pub const fn code(self) -> &'static str {
        match self {
            Self::InvalidRequest => "invalid_render_request",
            Self::UnsupportedVersion => "unsupported_version",
            Self::UnsafeUrl => "unsafe_render_url",
            Self::EmptyText => "empty_render_text",
            Self::OutputLimit { .. } => "output_limit",
            Self::OutputEncoding => "output_encoding",
        }
    }
}

/// Decode the distinct renderer protocol without including input in diagnostics.
///
/// # Errors
/// Rejects malformed/unknown fields, unsupported versions, and everything [`render`] rejects.
pub fn render_json(input: &[u8]) -> Result<RenderResult, RenderError> {
    let request: RenderRequest =
        serde_json::from_slice(input).map_err(|_private_error| RenderError::InvalidRequest)?;
    if request.schema_version != RENDER_REQUEST_SCHEMA {
        return Err(RenderError::UnsupportedVersion);
    }
    render(&request.document)
}

/// Render a document without configuration, credentials, filesystem, or network access.
///
/// # Errors
/// Rejects unsafe link and image URLs, blank plain text, and output above
/// [`RENDER_OUTPUT_LIMIT_BYTES`]. Empty links render as spans.
pub fn render(document: &Document) -> Result<RenderResult, RenderError> {
    validate_urls(document)?;
    let result = RenderResult {
        schema_version: RENDER_RESULT_SCHEMA.to_owned(),
        text: text::render(document),
        html: html::render(document),
    };
    if result.text.trim().is_empty() {
        return Err(RenderError::EmptyText);
    }
    let requested = serde_json::to_vec(&result)
        .map_err(|_private_error| RenderError::OutputEncoding)?
        .len();
    if requested > RENDER_OUTPUT_LIMIT_BYTES {
        return Err(RenderError::OutputLimit { requested });
    }
    Ok(result)
}

fn validate_urls(document: &Document) -> Result<(), RenderError> {
    for section in &document.sections {
        match section {
            Section::Cards { rows, .. } | Section::Stories { rows, .. } => {
                for row in rows {
                    validate_link(&row.url)?;
                }
            }
            Section::Schedule { groups, .. } => {
                for row in groups.iter().flat_map(|group| &group.rows) {
                    validate_link(&row.url)?;
                    for image in &row.images {
                        validate_required_url(&image.url)?;
                    }
                }
            }
            Section::Facts { .. } => {}
            Section::Summary { action, links, .. } => {
                for link in action.iter().chain(links) {
                    validate_link(&link.url)?;
                }
            }
        }
    }
    Ok(())
}

fn validate_link(value: &str) -> Result<(), RenderError> {
    if value.is_empty() {
        Ok(())
    } else {
        validate_required_url(value)
    }
}

fn validate_required_url(value: &str) -> Result<(), RenderError> {
    let (scheme, remainder) = value.split_once("://").ok_or(RenderError::UnsafeUrl)?;
    let authority = remainder.split(['/', '?', '#']).next().unwrap_or_default();
    let before_query_or_fragment = value.split(['?', '#']).next().unwrap_or_default();
    if !(scheme.eq_ignore_ascii_case("http") || scheme.eq_ignore_ascii_case("https"))
        || authority.is_empty()
        || authority.contains('@')
        || value
            .chars()
            .any(|character| character.is_whitespace() || character.is_control())
        || before_query_or_fragment.contains('\\')
    {
        return Err(RenderError::UnsafeUrl);
    }
    let url = Url::parse(value).map_err(|_private_error| RenderError::UnsafeUrl)?;
    if url.host_str().is_none() || !url.username().is_empty() || url.password().is_some() {
        return Err(RenderError::UnsafeUrl);
    }
    Ok(())
}
