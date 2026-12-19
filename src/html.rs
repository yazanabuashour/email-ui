use std::fmt::Write as _;

use crate::{Document, Section};

mod components;
mod digest;
mod styles;

use styles::{COPY, FOOT, HAIR, INK, MONO, NOTE, PAPER, PROOF, SANS, SERIF, SOURCE};

const TABLE: &str = r#"<table role="presentation" width="100%" cellspacing="0" cellpadding="0" border="0" style="table-layout:fixed">"#;

pub fn render(document: &Document) -> String {
    let mut output = document_start(document);
    masthead(&mut output, document);
    for section in &document.sections {
        section_start(&mut output, section);
        match section {
            Section::Cards { rows, .. } => components::cards(&mut output, rows),
            Section::Stories { rows, .. } => components::stories(&mut output, rows),
            Section::Schedule { groups, .. } => components::schedule(&mut output, groups),
            Section::Facts { rows, .. } => digest::facts(&mut output, rows),
            Section::Summary {
                lead,
                action,
                lines,
                links,
                ..
            } => digest::summary(&mut output, lead, action.as_ref(), lines, links),
        }
        output.push_str("</td></tr>\n");
    }
    endmatter(&mut output, document);
    output.push_str(
        "</table></td></tr></table>\n<!--[if mso]></td></tr></table><![endif]-->\n</td></tr></table>\n</body>\n</html>",
    );
    output
}

fn document_start(document: &Document) -> String {
    let mut output = format!(
        r#"<!doctype html>
<html lang="en">
<head>
<meta charset="utf-8">
<meta name="viewport" content="width=device-width, initial-scale=1">
<meta name="color-scheme" content="light dark">
<meta name="supported-color-schemes" content="light dark">
<title>{}</title>
"#,
        escape(&document.title),
    );
    styles::stylesheet(&mut output);
    let _body = writeln!(
        output,
        r#"</head>
<body class="paper ink" style="margin:0;padding:0;background-color:{PAPER};color:{INK};font-family:{SANS};-webkit-text-size-adjust:100%">"#
    );
    if !document.preheader.is_empty() {
        let _preview = writeln!(
            output,
            r#"<div aria-hidden="true" style="display:none;max-height:0;overflow:hidden;opacity:0;mso-hide:all">{}</div>"#,
            escape(&document.preheader)
        );
    }
    let _frame = writeln!(
        output,
        r#"<table role="presentation" width="100%" cellspacing="0" cellpadding="0" border="0" class="paper" style="background-color:{PAPER};table-layout:fixed"><tr><td align="center">
<!--[if mso]><table role="presentation" width="680" cellspacing="0" cellpadding="0" border="0"><tr><td><![endif]-->
<table role="presentation" width="100%" cellspacing="0" cellpadding="0" border="0" style="max-width:680px;table-layout:fixed"><tr>
<td class="page ink" align="left" style="padding:24px 20px;color:{INK};font-family:{SANS};font-size:16px;line-height:24px;font-variant-numeric:tabular-nums;word-wrap:break-word;overflow-wrap:anywhere">
{TABLE}"#
    );
    output
}

fn masthead(output: &mut String, document: &Document) {
    let heading = &document.heading;
    let deck = &document.preheader;
    let edition = &document.header.edition;
    let date = &document.header.date;
    let has_issue = !edition.is_empty() || !date.is_empty();
    let has_title = !heading.is_empty() || !deck.is_empty();
    if !has_issue && !has_title {
        return;
    }
    output.push_str("<tr><td>");
    if has_issue && has_title {
        output.push_str(TABLE);
        output.push_str(r#"<tr><td class="head" valign="middle" style="display:block">"#);
    }
    if !heading.is_empty() {
        let (class, size, height) = if has_issue && heading.chars().count() <= 18 {
            ("name", 40, 44)
        } else {
            ("subject", 26, 32)
        };
        let _title = write!(
            output,
            r#"<h1 class="ink {class}" style="margin:0;color:{INK};font-family:{SERIF};font-size:{size}px;line-height:{height}px;letter-spacing:-0.035em;text-wrap:balance">{}</h1>"#,
            escape(heading)
        );
    }
    if !deck.is_empty() {
        let gap = if heading.is_empty() { 0 } else { 4 };
        let _deck = write!(
            output,
            r#"<div class="copy" style="padding-top:{gap}px;color:{COPY};font-size:15px;line-height:22px">{}</div>"#,
            escape(deck)
        );
    }
    if has_issue && has_title {
        output.push_str(
            r#"</td><td class="issue" valign="middle" style="display:block;padding-top:8px">"#,
        );
    }
    if !edition.is_empty() {
        let _edition = write!(
            output,
            r#"<span class="proof" style="color:{PROOF};display:inline-block;font-size:12px;line-height:20px;font-weight:700;letter-spacing:0.14em;text-transform:uppercase">{}</span>"#,
            escape(edition)
        );
    }
    if !date.is_empty() {
        let gap = if edition.is_empty() { 0 } else { 12 };
        let _date = write!(
            output,
            r#"<span class="src" style="color:{SOURCE};display:inline-block;padding-left:{gap}px;font-family:{MONO};font-size:13px;line-height:20px">{}</span>"#,
            escape(date)
        );
    }
    if has_issue && has_title {
        output.push_str("</td></tr></table>");
    }
    output.push_str("</td></tr>\n");
}

fn section_start(output: &mut String, section: &Section) {
    let heading = section.heading();
    if heading.is_empty() {
        output.push_str(r#"<tr><td style="padding-top:16px">"#);
        return;
    }
    let face = if matches!(
        section,
        Section::Summary { action: Some(link), .. } if !link.label.is_empty()
    ) {
        "normal"
    } else {
        "italic"
    };
    let _result = write!(
        output,
        r#"<tr><td style="padding-top:32px">{TABLE}<tr>
<td class="fill" width="32" height="3" style="background-color:{PROOF};width:32px;height:3px;font-size:0;line-height:0"></td>
<td valign="middle"><div class="hair" style="border-top:1px solid {HAIR};font-size:0;line-height:0"></div></td>
</tr></table>
<h2 class="ink" style="margin:12px 0 16px;color:{INK};font-family:{SERIF};font-style:{face};font-size:26px;line-height:32px;letter-spacing:-0.02em;text-wrap:balance">{}</h2>"#,
        escape(heading)
    );
}

fn endmatter(output: &mut String, document: &Document) {
    if let Some(notice) = &document.notice
        && (!notice.label.is_empty() || !notice.text.is_empty())
    {
        let _note = write!(
            output,
            r#"<tr><td style="padding-top:28px"><div class="note copy" style="padding:16px;background-color:{NOTE};color:{COPY};font-size:14px;line-height:20px">"#
        );
        if !notice.label.is_empty() {
            let _label = write!(
                output,
                r#"<strong class="ink" style="color:{INK}">{}</strong>"#,
                escape(&notice.label)
            );
            if !notice.text.is_empty() {
                output.push_str(" · ");
            }
        }
        output.push_str(&escape(&notice.text));
        output.push_str("</div></td></tr>\n");
    }
    if !document.footer.is_empty() {
        let _footer = writeln!(
            output,
            r#"<tr><td class="foot" style="padding-top:20px;color:{FOOT};font-size:13px;line-height:20px">{}</td></tr>"#,
            escape(&document.footer)
        );
    }
}

fn escape(value: &str) -> String {
    value
        .replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
        .replace('"', "&quot;")
        .replace('\'', "&#39;")
}
