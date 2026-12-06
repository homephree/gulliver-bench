//! A placed scene as SVG. Positions are already fixed, so this only writes shapes. Every shape
//! carries `data-element`, which is what makes it clickable in the window.

use super::compose::{
    GROUP_TITLE, KIND_HEIGHT, KIND_SIZE, LABEL_SIZE, PAD, ROW_HEIGHT, ROW_SIZE, TITLE_HEIGHT,
    TITLE_SIZE,
};
use super::data::{LinkKind, Mark};
use super::place::{Placed, Shape};
use std::fmt::Write;

/// Soft fills and their strong outlines, used in turn.
pub const TONES: [(&str, &str); 10] = [
    ("#eef4fb", "#3b6ea5"),
    ("#f1f7ee", "#4f8a3c"),
    ("#fbf3ea", "#b06a1f"),
    ("#f6eff9", "#7d4a9c"),
    ("#fbeeee", "#b04545"),
    ("#ecf7f6", "#2f8580"),
    ("#f7f6ea", "#8a7f24"),
    ("#f0f0f4", "#5a5f78"),
    ("#fdf0f6", "#a8447a"),
    ("#eef6f1", "#3c7d5c"),
];

/// The colour a mark is drawn in, and a word for the page's styles.
fn marked(mark: &Option<Mark>) -> Option<(&'static str, &'static str)> {
    match mark {
        Some(Mark::Added) => Some(("#2e8b3d", "added")),
        Some(Mark::Removed) => Some(("#c03a3a", "removed")),
        Some(Mark::Changed) => Some(("#c98a0c", "changed")),
        None => None,
    }
}

fn escape(text: &str) -> String {
    text.replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
        .replace('"', "&quot;")
}

pub fn svg(placed: &Placed) -> String {
    let mut out = String::new();
    let (width, height) = (placed.width.ceil().max(1.0), placed.height.ceil().max(1.0));
    let _ = writeln!(
        out,
        r##"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 {width} {height}" width="{width}" height="{height}" font-family="Inter, -apple-system, Helvetica, Arial, sans-serif">
<defs>
<marker id="arrow" viewBox="0 0 10 10" refX="9" refY="5" markerWidth="7" markerHeight="7" orient="auto-start-reverse"><path d="M0 0L10 5L0 10z" fill="#55606e"/></marker>
<marker id="parent" viewBox="0 0 12 12" refX="11" refY="6" markerWidth="10" markerHeight="10" orient="auto-start-reverse"><path d="M1 1L11 6L1 11z" fill="#fff" stroke="#55606e"/></marker>
</defs>
<rect width="100%" height="100%" fill="#ffffff"/>"##
    );
    for shape in &placed.shapes {
        match shape {
            Shape::Container {
                x,
                y,
                width,
                height,
                label,
                kind,
                tone,
                element,
                grouping,
                mark,
            } => {
                let (fill, mut line) = TONES[tone % TONES.len()];
                if let Some((colour, _)) = marked(mark) {
                    line = colour;
                }
                let down = if kind.is_some() { KIND_HEIGHT } else { 0.0 };
                let _ = write!(
                    out,
                    r##"<g class="container{}{}" data-element="{}"><rect x="{x}" y="{y}" width="{width}" height="{height}" rx="8" fill="{fill}" fill-opacity="0.75" stroke="{line}" stroke-opacity="{}"/>"##,
                    if *grouping { " grouping" } else { " thing" },
                    marked(mark)
                        .map(|(_, word)| format!(" {word}"))
                        .unwrap_or_default(),
                    escape(element),
                    if *grouping && mark.is_none() {
                        "0.35"
                    } else {
                        "0.9"
                    },
                );
                if let Some(kind) = kind {
                    let _ = write!(
                        out,
                        r##"<text x="{}" y="{}" font-size="{KIND_SIZE}" fill="{line}">«{}»</text>"##,
                        x + 14.0,
                        y + 15.0,
                        escape(kind)
                    );
                }
                let _ = writeln!(
                    out,
                    r##"<text x="{}" y="{}" font-size="{TITLE_SIZE}" font-weight="600" fill="{line}">{}</text></g>"##,
                    x + 14.0,
                    y + down + GROUP_TITLE - 9.0,
                    escape(label)
                );
            }
            Shape::Link {
                points,
                kind,
                from,
                to,
                name,
                label,
                mark,
            } => {
                let (colour, word, wide) = match marked(mark) {
                    Some((colour, word)) => (colour, word, "2"),
                    None => ("#55606e", "", "1.1"),
                };
                let path: Vec<String> = points
                    .iter()
                    .enumerate()
                    .map(|(i, (x, y))| format!("{}{x:.1} {y:.1}", if i == 0 { "M" } else { "L" }))
                    .collect();
                let (marker, mut dash) = match kind {
                    LinkKind::Extends => ("parent", r#" stroke-dasharray="5 3""#),
                    LinkKind::Reference | LinkKind::Relationship => ("arrow", ""),
                };
                if *mark == Some(Mark::Removed) {
                    dash = r#" stroke-dasharray="2 4""#;
                }
                let _ = write!(
                    out,
                    r##"<g class="link {word}" data-from="{}" data-to="{}" data-name="{}"><path d="{}" fill="none" stroke="{colour}" stroke-width="{wide}"{dash} marker-end="url(#{marker})"/>"##,
                    escape(from),
                    escape(to),
                    escape(name.as_deref().unwrap_or("")),
                    path.join(" ")
                );
                if let Some((x, y, text)) = label {
                    let _ = write!(
                        out,
                        r##"<text x="{}" y="{}" font-size="{LABEL_SIZE}" fill="{colour}" paint-order="stroke" stroke="#ffffff" stroke-width="3">{}</text>"##,
                        x + 3.0,
                        y + 10.0,
                        escape(text)
                    );
                }
                out.push_str("</g>\n");
            }
            Shape::Box {
                x,
                y,
                width,
                height,
                label,
                kind,
                tone,
                element,
                rows,
                holds,
                mark,
                faded,
            } => {
                let (mut fill, mut line) = TONES[tone % TONES.len()];
                let mut body = if holds.is_some() { fill } else { "#ffffff" };
                let mut dashed = if holds.is_some() {
                    r#" stroke-dasharray="4 2""#
                } else {
                    ""
                };
                let mut word = "";
                if let Some((colour, name)) = marked(mark) {
                    line = colour;
                    word = name;
                    body = match mark {
                        Some(Mark::Added) => "#e9f7ec",
                        Some(Mark::Removed) => "#fbeaea",
                        _ => "#fdf5e1",
                    };
                    if *mark == Some(Mark::Removed) {
                        dashed = r#" stroke-dasharray="3 3""#;
                    }
                }
                fill = body;
                let (ink, soft) = if *faded {
                    ("#9aa3ae", "#aab1ba")
                } else {
                    ("#1d2430", "#3a4350")
                };
                if *faded && mark.is_none() {
                    (fill, line, dashed) = ("#f6f7f9", "#b6bcc5", r#" stroke-dasharray="2 3""#);
                }
                let down = if kind.is_some() { KIND_HEIGHT } else { 0.0 };
                let _ = write!(
                    out,
                    r##"<g class="box {word}" data-tone="{tone}" data-element="{}"><rect x="{x}" y="{y}" width="{width}" height="{height}" rx="4" fill="{fill}" stroke="{line}" stroke-width="{}"{dashed}/>"##,
                    escape(element),
                    if mark.is_some() { "2" } else { "1" },
                );
                if let Some(kind) = kind {
                    let _ = write!(
                        out,
                        r##"<text x="{}" y="{}" font-size="{KIND_SIZE}" fill="{line}">«{}»</text>"##,
                        x + PAD,
                        y + 14.0,
                        escape(kind)
                    );
                }
                let _ = write!(
                    out,
                    r##"<text x="{}" y="{}" font-size="{TITLE_SIZE}" font-weight="600" fill="{ink}">{}</text>"##,
                    x + PAD,
                    y + down + TITLE_HEIGHT - 9.0,
                    escape(label)
                );
                let top = y + down + TITLE_HEIGHT;
                if let Some(holds) = holds {
                    let _ = write!(
                        out,
                        r##"<text x="{}" y="{}" font-size="{ROW_SIZE}" fill="#3a4350">{holds} inside</text>"##,
                        x + PAD,
                        top + ROW_HEIGHT - 3.5
                    );
                } else if !rows.is_empty() {
                    let _ = write!(
                        out,
                        r##"<line x1="{x}" y1="{top}" x2="{}" y2="{top}" stroke="{line}" stroke-opacity="0.4"/>"##,
                        x + width
                    );
                    for (index, row) in rows.iter().enumerate() {
                        let _ = write!(
                            out,
                            r##"<text x="{}" y="{}" font-size="{ROW_SIZE}" fill="{soft}">{}</text>"##,
                            x + PAD,
                            top + index as f64 * ROW_HEIGHT + ROW_HEIGHT - 3.5,
                            escape(row)
                        );
                    }
                }
                out.push_str("</g>\n");
            }
        }
    }
    out.push_str("</svg>\n");
    out
}
