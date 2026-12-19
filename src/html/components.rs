use std::fmt::Write as _;

use crate::{Image, Row, ScheduleGroup, ScheduleRow};

use super::styles::{COPY, CREST, INK, MONO, PROOF, SANS, SERIF, SOURCE};
use super::{TABLE, escape};

#[derive(Clone, Copy)]
enum Voice {
    Release,
    Story,
    Matchup,
}

pub fn cards(output: &mut String, rows: &[Row]) {
    entries(output, rows, Voice::Release);
}

pub fn stories(output: &mut String, rows: &[Row]) {
    entries(output, rows, Voice::Story);
}

fn entries(output: &mut String, rows: &[Row], voice: Voice) {
    for (index, row) in rows.iter().enumerate() {
        spaced_entry(output, index != 0, |html| {
            entry(html, voice, &row.title, &row.eyebrow, &row.url);
        });
    }
}

fn spaced_entry(output: &mut String, spaced: bool, render: impl FnOnce(&mut String)) {
    if spaced {
        output.push_str(r#"<div style="padding-top:20px">"#);
    }
    render(output);
    if spaced {
        output.push_str("</div>");
    }
}

fn entry(output: &mut String, voice: Voice, title: &str, caption: &str, url: &str) {
    let (class, font, size) = match voice {
        Voice::Release => ("title", MONO, 16),
        Voice::Story => ("title story", SERIF, 20),
        Voice::Matchup => ("title", SANS, 16),
    };
    if url.is_empty() {
        let _start = write!(
            output,
            r#"<span class="ink" style="display:block;color:{INK}">"#
        );
    } else {
        let _start = write!(
            output,
            r#"<a href="{}" class="ink" style="display:block;min-height:44px;color:{INK};text-decoration:none">"#,
            escape(url)
        );
    }
    if !title.is_empty() {
        let _title = write!(
            output,
            r#"<span class="{class}" style="display:block;font-family:{font};font-size:{size}px;line-height:24px;font-weight:700;font-variant-numeric:tabular-nums;letter-spacing:-0.015em;text-wrap:balance">"#
        );
        if caption.is_empty() && !url.is_empty() {
            arrow(output);
        }
        output.push_str(&escape(title));
        output.push_str("</span>");
    }
    if !caption.is_empty() {
        let (family, caption_size) = match voice {
            Voice::Matchup => (MONO, 12),
            Voice::Release | Voice::Story => (SANS, 14),
        };
        let _caption = write!(
            output,
            r#"<span class="src" style="display:block;padding-top:4px;color:{SOURCE};font-family:{family};font-size:{caption_size}px;line-height:20px;font-weight:400">"#
        );
        if !url.is_empty() {
            arrow(output);
        }
        output.push_str(&escape(caption));
        output.push_str("</span>");
    }
    output.push_str(if url.is_empty() { "</span>" } else { "</a>" });
}

pub fn arrow(output: &mut String) {
    let _result = write!(
        output,
        r#"<span class="proof" aria-hidden="true" style="color:{PROOF};font-size:16px;line-height:0">&#8599;&#65038;&nbsp;</span>"#
    );
}

pub fn schedule(output: &mut String, groups: &[ScheduleGroup]) {
    for (index, group) in groups.iter().enumerate() {
        if !group.heading.is_empty() {
            let gap = if index == 0 { 0 } else { 28 };
            let _heading = write!(
                output,
                r#"<h3 class="proof" style="margin:{gap}px 0 12px;color:{PROOF};font-size:12px;line-height:20px;letter-spacing:0.14em;text-transform:uppercase">{}</h3>"#,
                escape(&group.heading)
            );
        }
        for (position, row) in group.rows.iter().enumerate() {
            let spaced = position != 0 || (index != 0 && group.heading.is_empty());
            spaced_entry(output, spaced, |html| matchup(html, row));
        }
    }
}

fn matchup(output: &mut String, row: &ScheduleRow) {
    let date = [&row.weekday, &row.day, &row.month]
        .into_iter()
        .filter(|part| !part.is_empty())
        .map(|part| escape(part))
        .collect::<Vec<_>>()
        .join(" ");
    if date.is_empty() && row.images.is_empty() {
        entry(output, Voice::Matchup, &row.title, &row.metadata, &row.url);
        return;
    }
    let class = if row.images.is_empty() || date.is_empty() {
        "when date"
    } else {
        "when"
    };
    let _start = write!(
        output,
        r#"{TABLE}<tr><td class="{class}" valign="middle" style="display:block">"#
    );
    if !date.is_empty() {
        let _date = write!(
            output,
            r#"<span class="copy" style="display:inline-block;vertical-align:middle;color:{COPY};font-family:{MONO};font-variant-numeric:tabular-nums;font-size:13px;line-height:20px;font-weight:600">{date}</span>"#
        );
    }
    if !row.images.is_empty() {
        crests(output, &row.images, !date.is_empty());
    }
    output.push_str(
        r#"</td><td class="game" valign="middle" style="display:block;padding-top:8px">"#,
    );
    entry(output, Voice::Matchup, &row.title, &row.metadata, &row.url);
    output.push_str("</td></tr></table>");
}

fn crests(output: &mut String, images: &[Image], after_date: bool) {
    let gap = if after_date { 12 } else { 0 };
    // A flat image layer can survive clients that invert only solid fills.
    let _well = write!(
        output,
        r#"<span class="crest" style="display:inline-block;vertical-align:middle;margin-left:{gap}px;background-color:{CREST};background-image:linear-gradient({CREST},{CREST});border-radius:6px;white-space:nowrap;line-height:0;font-size:0">"#
    );
    for image in images.iter().take(2) {
        let _image = write!(
            output,
            r#"<img src="{}" alt="" width="28" height="28" style="vertical-align:middle;padding:4px;border:0;object-fit:contain">"#,
            escape(&image.url)
        );
    }
    output.push_str("</span>");
}
