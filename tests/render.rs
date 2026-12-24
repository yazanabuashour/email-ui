#![expect(
    clippy::indexing_slicing,
    clippy::panic_in_result_fn,
    reason = "fixture mutations and assertions protect the public render contract"
)]

use email_ui::{
    Document, RENDER_OUTPUT_LIMIT_BYTES, RENDER_REQUEST_SCHEMA, RenderError, RenderRequest, render,
    render_json,
};
use serde_json::{Value, json};

const DOCUMENT: &str = include_str!("fixtures/rich-evening.json");

#[test]
fn rich_document_uses_responsive_email_markup_and_matches_both_entry_points()
-> Result<(), Box<dyn std::error::Error>> {
    let document: Document = serde_json::from_str(DOCUMENT)?;
    let result = render(&document)?;
    for required in [
        r#"<meta name="color-scheme" content="light dark">"#,
        r#"<meta name="supported-color-schemes" content="light dark">"#,
        "@media (prefers-color-scheme: dark)",
        "[data-ogsc]",
        "[data-ogsb]",
        "<!--[if mso]>",
        r#"alt="""#,
        "linear-gradient(#969188,#969188)",
        "Release &lt;one&gt;",
        "Source &lt;one&gt; &amp; source two unavailable",
    ] {
        assert!(
            result.html.contains(required),
            "rich HTML must include {required}"
        );
    }
    assert_eq!(
        result.html.matches("<a ").count(),
        2,
        "only supplied destinations create links"
    );
    assert_eq!(
        result.html.matches("<img ").count(),
        1,
        "only the upcoming event has a crest"
    );
    let request = RenderRequest {
        schema_version: RENDER_REQUEST_SCHEMA.to_owned(),
        document,
    };
    assert_eq!(render_json(&serde_json::to_vec(&request)?)?, result);
    Ok(())
}

#[test]
fn urls_and_nested_fields_share_one_safe_contract() -> Result<(), Box<dyn std::error::Error>> {
    let document: Value = serde_json::from_str(DOCUMENT)?;
    for url in [
        "javascript:private-value-marker",
        "data:text/html,private-value-marker",
        "https://private-value-marker@example.test/",
        "https://@example.test/",
        "https:///private-value-marker",
        "https://example.test/\nprivate-value-marker",
        "https://example.test/ private-value-marker",
        "https://example.test\\private-value-marker?query=value",
        "https://example.test/path\\private-value-marker#fragment",
        // A permanent Unicode noncharacter stays invalid across Unicode data upgrades.
        "https://\u{ffff}.example.test/",
        "//example.test/private-value-marker",
    ] {
        let mut changed = document.clone();
        changed["sections"][0]["rows"][0]["url"] = json!(url);
        let typed: Document = serde_json::from_value(changed)?;
        assert_eq!(render(&typed), Err(RenderError::UnsafeUrl));
    }
    for images in [
        json!([{"url": ""}]),
        json!([
            {"url": "https://images.example/one.png"},
            {"url": "https://images.example/two.png"},
            {"url": "javascript:private-value-marker"}
        ]),
    ] {
        let mut image = document.clone();
        image["sections"][2]["groups"][0]["rows"][0]["images"] = images;
        assert_eq!(
            render(&serde_json::from_value(image.clone())?),
            Err(RenderError::UnsafeUrl),
            "all supplied image URLs must be safe, even when not displayed"
        );
        let request = json!({"schema_version": RENDER_REQUEST_SCHEMA, "document": image});
        assert_eq!(
            render_json(&serde_json::to_vec(&request)?),
            Err(RenderError::UnsafeUrl)
        );
    }
    let mut unknown = document.clone();
    unknown["sections"][2]["groups"][0]["rows"][0]["images"][0]["private-value-marker"] =
        json!("private-value-marker");
    let request = json!({"schema_version": RENDER_REQUEST_SCHEMA, "document": unknown});
    assert_eq!(
        render_json(&serde_json::to_vec(&request)?),
        Err(RenderError::InvalidRequest)
    );
    for (url, escaped) in [
        (
            "HTTP://example.test/?a=1&b=2",
            "HTTP://example.test/?a=1&amp;b=2",
        ),
        (
            r"https://example.test/article?pattern=\d",
            r"https://example.test/article?pattern=\d",
        ),
        (
            r"https://example.test/article#pattern=\d",
            r"https://example.test/article#pattern=\d",
        ),
    ] {
        let mut ordinary = document.clone();
        ordinary["sections"][0]["rows"][0]["url"] = json!(url);
        let result = render(&serde_json::from_value(ordinary)?)?;
        assert!(
            result.html.contains(escaped),
            "safe links retain exact original bytes before escaping"
        );
        assert!(
            result.text.contains(url),
            "plain text retains original URL bytes"
        );
    }
    Ok(())
}

#[test]
fn summary_escapes_content_and_omits_empty_headings() -> Result<(), Box<dyn std::error::Error>> {
    let mut document: Value = serde_json::from_str(DOCUMENT)?;
    document["heading"] = json!("");
    document["preheader"] = json!("");
    document["header"] = json!({"edition": "", "date": ""});
    document["footer"] = json!("");
    document["notice"] = Value::Null;
    document["sections"] = json!([{
        "kind": "summary", "heading": "", "lines": ["<&>\"'\nsecond line"],
        "links": [{"label": "No link <here>", "url": ""}]
    }]);
    let mut document: Document = serde_json::from_value(document)?;
    let result = render(&document)?;
    document.footer = "Footer marker".to_owned();
    let with_footer = render(&document)?;
    for absent in ["<h1", "<h2", "mso-hide", "href=", "&#8599;"] {
        assert!(
            !result.html.contains(absent),
            "empty fields must omit {absent}"
        );
    }
    let serialized = serde_json::to_value(&document)?;
    assert!(
        serialized["sections"][0].get("lead").is_none()
            && serialized["sections"][0].get("action").is_none(),
        "plain summaries omit default lead and action keys on serialization"
    );
    assert!(
        result.html.contains("white-space:pre-wrap"),
        "preserve caller whitespace"
    );
    assert_eq!(
        with_footer.html.matches("<tr>").count().checked_sub(1),
        Some(result.html.matches("<tr>").count()),
        "omitting the footer removes its row, regardless of its styling"
    );
    assert_eq!(
        with_footer.text,
        format!("{}\nFooter marker\n", result.text)
    );
    assert!(
        result
            .html
            .contains("&lt;&amp;&gt;&quot;&#39;\nsecond line</p>"),
        "summary content uses the original escaping rules"
    );
    assert!(
        result.html.contains("No link &lt;here&gt;</span>"),
        "empty summary links use spans"
    );
    assert!(
        result
            .text
            .contains("<&>\"'\nsecond line\nNo link <here>\n"),
        "plain text preserves content and line breaks"
    );
    Ok(())
}

fn request(sections: &Value) -> serde_json::Result<Vec<u8>> {
    serde_json::to_vec(&json!({
        "schema_version": RENDER_REQUEST_SCHEMA,
        "document": {
            "title": "Digest", "heading": "", "preheader": "", "footer": "",
            "header": {"edition": "", "date": ""}, "sections": sections
        }
    }))
}

#[test]
fn results_mailgate_cannot_send_are_rejected() -> Result<(), Box<dyn std::error::Error>> {
    for sections in [
        json!([]),
        json!([{"kind": "summary", "heading": "", "lines": [" \n"]}]),
    ] {
        assert_eq!(
            render_json(&request(&sections)?),
            Err(RenderError::EmptyText),
            "a title alone leaves the required plain text blank"
        );
    }

    let summary = |padding: usize| {
        request(&json!([{"kind": "summary", "heading": "", "lines": ["x".repeat(padding)]}]))
    };
    // The line appears once in each body, so the encoded size grows by two bytes per character.
    let small = serde_json::to_vec(&render_json(&summary(1)?)?)?.len();
    let room = RENDER_OUTPUT_LIMIT_BYTES
        .checked_sub(small)
        .ok_or("the smallest result exceeds the limit")?;
    let largest = room / 2 + 1;
    let accepted = serde_json::to_vec(&render_json(&summary(largest)?)?)?.len();
    assert!(
        RENDER_OUTPUT_LIMIT_BYTES - accepted < 2,
        "the boundary fixture must fill the limit, got {accepted}"
    );
    assert_eq!(
        render_json(&summary(largest + 1)?),
        Err(RenderError::OutputLimit {
            requested: accepted + 2
        })
    );
    Ok(())
}

#[test]
fn facts_preserve_partial_rows_and_separate_only_visible_peers()
-> Result<(), Box<dyn std::error::Error>> {
    let result = render_json(&request(&json!([
        { "kind": "facts", "heading": "", "rows": [
            {"label": "", "value": "", "detail": ""},
            {"label": "Eggs & milk", "value": "<$5", "detail": "Store's \"ad\""},
            {"label": "Garlic", "value": ""},
            {"label": "", "value": "Unverified"},
            {"label": "", "value": "", "detail": "Check the shelf"}
        ]}
    ]))?)?;
    assert_eq!(
        result.text,
        "\nEggs & milk: <$5\nStore's \"ad\"\nGarlic\nUnverified\nCheck the shelf\n"
    );
    assert_eq!(
        result.html.matches("border-top:1px").count(),
        3,
        "separate four visible facts"
    );
    assert!(
        !result.html.contains("<h2"),
        "empty facts heading adds no landmark"
    );
    for field in [
        "Eggs &amp; milk",
        "&lt;$5",
        "Store&#39;s &quot;ad&quot;",
        "Garlic",
        "Unverified",
        "Check the shelf",
    ] {
        assert!(
            result.html.contains(field),
            "missing escaped fact field {field}"
        );
    }
    Ok(())
}

#[test]
fn summary_only_promotes_an_explicit_action() -> Result<(), Box<dyn std::error::Error>> {
    let result = render_json(&request(&json!([
        {"kind": "summary", "heading": "Offer", "lead": "Today's <price>",
         "action": {"label": "Buy \"now\"", "url": "https://example.test/?a=1&b=2"},
         "lines": ["Cost: $1.69/lb.  Today"], "links": [{"label": "Source", "url": "https://example.test/"}]},
        {"kind": "summary", "heading": "", "lines": [], "action": {"label": "In store", "url": ""}},
        {"kind": "summary", "heading": "", "lines": [], "action": {"label": "", "url": "https://example.test/ignored"}},
        {"kind": "facts", "heading": "Items", "rows": []}
    ]))?)?;
    assert_eq!(
        result.text,
        concat!(
            "\nOffer\nToday's <price>\nBuy \"now\": https://example.test/?a=1&b=2\n",
            "Cost: $1.69/lb.  Today\nSource: https://example.test/\n\nIn store\n\n\nItems\n"
        )
    );
    assert!(
        !result.html.contains("https://example.test/ignored"),
        "an empty-label action adds no HTML link"
    );
    let mut rest = result.html.as_str();
    for part in [
        "Today&#39;s &lt;price&gt;",
        "mso-padding-alt",
        "https://example.test/?a=1&amp;b=2",
        "Buy &quot;now&quot;",
        "Cost: $1.69/lb.  Today</p>",
        "Source</a>",
        "In store</span>",
        "Items</h2>",
    ] {
        rest = rest
            .split_once(part)
            .ok_or_else(|| format!("missing or misplaced {part}"))?
            .1;
    }
    assert_eq!(
        result.html.matches("mso-padding-alt").count(),
        1,
        "only the action becomes a button"
    );
    assert_eq!(
        result.html.matches("&#8599;").count(),
        1,
        "only the linked reference gets an arrow"
    );
    Ok(())
}

#[test]
fn actions_validate_destinations_and_both_additions_reject_unknown_fields()
-> Result<(), Box<dyn std::error::Error>> {
    let invalid = json!([{
        "kind": "summary", "heading": "", "lines": [],
        "action": {"label": "", "url": "javascript:private-value-marker"}
    }]);
    assert_eq!(
        render_json(&request(&invalid)?),
        Err(RenderError::UnsafeUrl)
    );
    for section in [
        json!({"kind": "facts", "heading": "", "rows": [{"label": "x", "value": "y", "extra": "private"}]}),
        json!({"kind": "summary", "heading": "", "lines": [], "action": {"label": "x", "url": "", "extra": "private"}}),
    ] {
        assert_eq!(
            render_json(&request(&json!([section]))?),
            Err(RenderError::InvalidRequest)
        );
    }
    Ok(())
}
