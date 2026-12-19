use std::fmt::Write as _;

use crate::{Fact, Link};

use super::components::arrow;
use super::styles::{COPY, HAIR, INK, MONO, PAPER, PROOF, SANS, SOURCE};
use super::{TABLE, escape};

pub fn facts(output: &mut String, rows: &[Fact]) {
    let mut first = true;
    for row in rows {
        let has_pair = !row.label.is_empty() && !row.value.is_empty();
        let has_title = !row.label.is_empty() || !row.value.is_empty();
        if !has_title && row.detail.is_empty() {
            continue;
        }
        if !first {
            let _divider = write!(
                output,
                r#"<div class="hair" style="margin-top:12px;padding-top:12px;border-top:1px solid {HAIR}">"#
            );
        }
        if has_pair {
            output.push_str(TABLE);
            output.push_str(r#"<tr><td valign="top">"#);
        }
        if !row.label.is_empty() {
            let _label = write!(
                output,
                r#"<strong class="ink" style="color:{INK};font-size:16px;line-height:24px">{}</strong>"#,
                escape(&row.label)
            );
        }
        if has_pair {
            output.push_str(
                r#"</td><td width="42%" align="right" valign="top" style="padding-left:12px">"#,
            );
        }
        if !row.value.is_empty() {
            let _value = write!(
                output,
                r#"<strong class="ink" style="color:{INK};font-family:{MONO};font-size:15px;line-height:24px;font-variant-numeric:tabular-nums">{}</strong>"#,
                escape(&row.value)
            );
        }
        if has_pair {
            output.push_str("</td></tr></table>");
        }
        if !row.detail.is_empty() {
            let gap = if has_title { 4 } else { 0 };
            let _detail = write!(
                output,
                r#"<div class="src" style="padding-top:{gap}px;color:{SOURCE};font-size:14px;line-height:20px">{}</div>"#,
                escape(&row.detail)
            );
        }
        if !first {
            output.push_str("</div>");
        }
        first = false;
    }
}

pub fn summary(
    output: &mut String,
    lead: &str,
    action: Option<&Link>,
    lines: &[String],
    references: &[Link],
) {
    let action = action.filter(|link| !link.label.is_empty());
    let mut gap = if !lead.is_empty() || action.is_some() {
        offer(output, lead, action);
        16
    } else {
        0
    };
    for line in lines {
        let _line = write!(
            output,
            r#"<p class="copy" style="margin:{gap}px 0 0;color:{COPY};font-size:16px;line-height:24px;white-space:pre-wrap">{}</p>"#,
            escape(line)
        );
        gap = 12;
    }
    for link in references {
        if link.url.is_empty() {
            let _label = write!(
                output,
                r#"<span class="ink" style="display:block;padding:12px 0;color:{INK}">{}</span>"#,
                escape(&link.label)
            );
        } else {
            let _start = write!(
                output,
                r#"<a href="{}" class="proof" style="display:block;padding:12px 0;color:{PROOF};font-weight:600;text-decoration:none">"#,
                escape(&link.url)
            );
            arrow(output);
            output.push_str(&escape(&link.label));
            output.push_str("</a>");
        }
    }
}

fn offer(output: &mut String, lead: &str, action: Option<&Link>) {
    let paired = !lead.is_empty() && action.is_some();
    if paired {
        output.push_str(TABLE);
        output.push_str(r#"<tr><td class="offer" valign="middle" style="display:block">"#);
    }
    if !lead.is_empty() {
        let _lead = write!(
            output,
            r#"<div class="ink" style="color:{INK};font-size:18px;line-height:24px;font-weight:700">{}</div>"#,
            escape(lead)
        );
    }
    if paired {
        output.push_str(
            r#"</td><td class="buy" valign="middle" style="display:block;padding-top:12px">"#,
        );
    }
    if let Some(action) = action {
        button(output, action);
    }
    if paired {
        output.push_str("</td></tr></table>");
    }
}

fn button(output: &mut String, link: &Link) {
    let label = escape(&link.label);
    if link.url.is_empty() {
        let _label = write!(
            output,
            r#"<span class="ink" style="color:{INK}">{label}</span>"#
        );
        return;
    }
    let _action = write!(
        output,
        r#"<table role="presentation" cellspacing="0" cellpadding="0" border="0" style="max-width:100%"><tr>
<td class="fill" align="center" style="background-color:{PROOF};border-radius:6px;mso-padding-alt:12px 24px">
<a href="{}" class="rev" style="display:block;padding:12px 24px;color:{PAPER};font-family:{SANS};font-size:16px;line-height:20px;font-weight:700;text-decoration:none">{label}</a>
</td></tr></table>"#,
        escape(&link.url)
    );
}
