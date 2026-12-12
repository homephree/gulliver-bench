//! A document read: its front matter, what it points at and on which line, and its Markdown made
//! into what a page can show.
//!
//! A document points at the model in two ways (DESIGN.md §6.2). A link to a thing is the thing's
//! id after `@`: `[evening clinic](@corner-clinic#svc-evening)`. A picture is a view, drawn each
//! time the text is read: `![Who is affected](view:flow)`, or of a schema or model the document
//! was not made from, `view:map@corner-clinic`, or starting from a thing,
//! `view:neighbourhood@corner-clinic#svc-evening`.
//!
//! Markdown is read by `pulldown-cmark`. HTML written into a document is shown as the text it is
//! and never run, and a link is followed only to a web address.

use pulldown_cmark::{CowStr, Event, MetadataBlockKind, Options, Parser, Tag, TagEnd};
use pulldown_cmark_escape::escape_html;
use serde::Deserialize;

/// What begins a link to a thing.
const THING: char = '@';
/// What begins a picture that is a view.
const VIEW: &str = "view:";
/// How a web address may begin, for a link that leaves the model.
const WEB: [&str; 3] = ["https://", "http://", "mailto:"];

/// What a document says of itself, above its text.
#[derive(Debug, Clone, Default, Deserialize)]
#[serde(default)]
pub struct Front {
    /// What the document is called.
    pub title: Option<String>,
    /// What it was made from: `flow of @corner-clinic`.
    pub view: Option<String>,
}

impl Front {
    /// Returns the id of the schema or model the document was made from, when it says.
    pub fn made_from(&self) -> Option<&str> {
        let (_, target) = self.view.as_deref()?.rsplit_once(" of ")?;
        target.trim().strip_prefix(THING)
    }
}

/// What a link or a picture of a document points at.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Reference {
    /// A schema or model, or one thing of it: `@corner-clinic#svc-evening`.
    Thing {
        /// The id of the schema or model.
        target: String,
        /// The last part of the thing's id. Without it, the schema or model itself.
        thing: Option<String>,
    },
    /// A view to be drawn: `view:flow`, `view:map@corner-clinic`.
    Picture {
        /// The view's name.
        view: String,
        /// The id of the schema or model. Without it, the one the document was made from.
        target: Option<String>,
        /// The thing the view starts from, for a view that starts from one.
        focus: Option<String>,
    },
    /// A web address.
    Web,
    /// Anything else: the bench does not follow it.
    Other,
}

impl Reference {
    /// Reads where a link or a picture points.
    pub fn of(destination: &str) -> Reference {
        let parts = |said: &str| match said.split_once('#') {
            Some((target, thing)) => (target.to_string(), Some(thing.to_string())),
            None => (said.to_string(), None),
        };
        if let Some(said) = destination.strip_prefix(THING) {
            let (target, thing) = parts(said);
            return Reference::Thing { target, thing };
        }
        if let Some(said) = destination.strip_prefix(VIEW) {
            let (view, of) = match said.split_once(THING) {
                Some((view, of)) => (view, Some(parts(of))),
                None => (said, None),
            };
            let (target, focus) = of.map_or((None, None), |(target, focus)| (Some(target), focus));
            return Reference::Picture {
                view: view.to_string(),
                target,
                focus,
            };
        }
        if WEB.iter().any(|begins| destination.starts_with(begins)) {
            return Reference::Web;
        }
        Reference::Other
    }
}

/// Whether a reference stands in a document as a link or as a picture.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Standing {
    /// `[words](where)`.
    Link,
    /// `![words](where)`.
    Picture,
}

/// One place a document points from.
#[derive(Debug, Clone)]
pub struct Pointer {
    /// The line of the file it is on, counted from one.
    pub line: usize,
    /// Whether it is a link or a picture.
    pub standing: Standing,
    /// Where it points, as the document writes it.
    pub written: String,
    /// Where it points.
    pub reference: Reference,
}

/// A document, read.
#[derive(Debug, Clone, Default)]
pub struct Read {
    /// What it says of itself.
    pub front: Front,
    /// Why its front matter could not be read, when it could not.
    pub unreadable: Option<String>,
    /// Every link and picture, in reading order.
    pub pointers: Vec<Pointer>,
}

/// Returns how Markdown is read: with front matter, tables and the rest a person expects.
fn options() -> Options {
    Options::ENABLE_YAML_STYLE_METADATA_BLOCKS
        | Options::ENABLE_TABLES
        | Options::ENABLE_STRIKETHROUGH
        | Options::ENABLE_FOOTNOTES
}

/// Returns whether an event begins a document's front matter.
fn begins_front(event: &Event) -> bool {
    matches!(
        event,
        Event::Start(Tag::MetadataBlock(MetadataBlockKind::YamlStyle))
    )
}

/// Reads a document: its front matter and what it points at.
pub fn read(text: &str) -> Read {
    let mut read = Read::default();
    let mut in_front = false;
    for (event, at) in Parser::new_ext(text, options()).into_offset_iter() {
        let pointer = |standing, written: &CowStr| Pointer {
            line: 1 + text[..at.start].matches('\n').count(),
            standing,
            written: written.to_string(),
            reference: Reference::of(written),
        };
        match event {
            event if begins_front(&event) => in_front = true,
            Event::End(TagEnd::MetadataBlock(_)) => in_front = false,
            Event::Text(front) if in_front => match serde_saphyr::from_str(&front) {
                Ok(front) => read.front = front,
                Err(problem) => read.unreadable = Some(problem.to_string()),
            },
            Event::Start(Tag::Link { dest_url, .. }) => {
                read.pointers.push(pointer(Standing::Link, &dest_url));
            }
            Event::Start(Tag::Image { dest_url, .. }) => {
                read.pointers.push(pointer(Standing::Picture, &dest_url));
            }
            _ => {}
        }
    }
    read
}

/// What a pointer was found to point at.
#[derive(Debug, Clone, PartialEq)]
pub enum Found {
    /// A thing that is there: its id in full, and the schema or model it is of.
    Thing {
        /// The thing's id in full.
        id: String,
        /// The schema or model, as `view` takes it.
        target: String,
    },
    /// A view that can be drawn: what `view` is to be asked.
    Picture(serde_json::Value),
    /// A web address.
    Web,
    /// Nothing that is there, or nothing the bench follows, and why.
    Missing(String),
}

/// Writes text so that it can stand in HTML, between tags or as an attribute's value.
fn escaped(text: &str) -> String {
    let mut written = String::new();
    // Writing into a `String` cannot fail.
    let _ = escape_html(&mut written, text);
    written
}

/// Writes the tag a link opens with, and the tag that closes it.
fn link(found: &Found, written: &str) -> (String, &'static str) {
    match found {
        Found::Thing { id, target } => {
            let (id, target) = (escaped(id), escaped(target));
            let open = format!(r#"<a class="thing" data-thing="{id}" data-target="{target}">"#);
            (open, "</a>")
        }
        Found::Web => {
            let open = format!(
                r#"<a href="{}" target="_blank" rel="noopener noreferrer">"#,
                escaped(written)
            );
            (open, "</a>")
        }
        Found::Missing(why) => {
            let open = format!(r#"<span class="missing" title="{}">"#, escaped(why));
            (open, "</span>")
        }
        Found::Picture(_) => ("<span>".to_string(), "</span>"),
    }
}

/// Writes a picture: the place the page draws a view in, with what to ask for, or what is wrong
/// with it.
fn picture(found: &Found, caption: &str) -> String {
    let caption = escaped(caption);
    match found {
        Found::Picture(ask) => format!(
            r#"<span class="view" data-ask="{}"><span class="caption">{caption}</span></span>"#,
            escaped(&ask.to_string())
        ),
        Found::Missing(why) => format!(
            r#"<span class="view missing"><span class="caption">{caption}</span> {}</span>"#,
            escaped(why)
        ),
        Found::Thing { .. } | Found::Web => format!(
            r#"<span class="view missing"><span class="caption">{caption}</span> A picture in a text is a view: <code>view:</code> and the view's name.</span>"#
        ),
    }
}

/// A document's Markdown being made into HTML.
struct Shown<'a, F: FnMut(&Pointer) -> Found> {
    /// The document's pointers, in the order they are met.
    pointers: std::slice::Iter<'a, Pointer>,
    /// What says what each points at.
    find: F,
    /// The tags that close the links that are open.
    closing: Vec<&'static str>,
    /// The picture being read, and its caption so far.
    picture: Option<(Found, String)>,
    /// Whether the front matter is being passed over.
    in_front: bool,
}

impl<'a, F: FnMut(&Pointer) -> Found> Shown<'a, F> {
    /// Finds what the next pointer of the document points at.
    fn next_found(&mut self) -> (Found, String) {
        match self.pointers.next() {
            Some(pointer) => ((self.find)(pointer), pointer.written.clone()),
            None => (
                Found::Missing("nothing is pointed at".to_string()),
                String::new(),
            ),
        }
    }

    /// Returns what stands in the HTML for one event of the Markdown: nothing, the event itself,
    /// or tags of the bench's own.
    fn event(&mut self, event: Event<'a>) -> Option<Event<'a>> {
        let html = |text: String| Some(Event::Html(text.into()));
        match event {
            event if begins_front(&event) => {
                self.in_front = true;
                None
            }
            Event::End(TagEnd::MetadataBlock(_)) => {
                self.in_front = false;
                None
            }
            _ if self.in_front => None,
            Event::Start(Tag::Image { .. }) => {
                let (found, _) = self.next_found();
                self.picture = Some((found, String::new()));
                None
            }
            Event::End(TagEnd::Image) => {
                let (found, caption) = self.picture.take()?;
                html(picture(&found, &caption))
            }
            Event::Text(words) | Event::Code(words) if self.picture.is_some() => {
                let (_, caption) = self.picture.as_mut()?;
                caption.push_str(&words);
                None
            }
            _ if self.picture.is_some() => None,
            Event::Start(Tag::Link { .. }) => {
                let (found, written) = self.next_found();
                let (open, close) = link(&found, &written);
                self.closing.push(close);
                html(open)
            }
            Event::End(TagEnd::Link) => html(self.closing.pop().unwrap_or_default().to_string()),
            // HTML a person wrote is shown as what it is, and never run.
            Event::Html(written) | Event::InlineHtml(written) => Some(Event::Text(written)),
            other => Some(other),
        }
    }
}

/// Makes a document's Markdown into HTML. `find` says what each pointer of `read` points at. A
/// thing is a link the page selects by; a picture is a place the page draws a view in.
pub fn html(text: &str, read: &Read, find: impl FnMut(&Pointer) -> Found) -> String {
    let mut shown = Shown {
        pointers: read.pointers.iter(),
        find,
        closing: Vec::new(),
        picture: None,
        in_front: false,
    };
    let events = Parser::new_ext(text, options()).filter_map(|event| shown.event(event));
    let mut written = String::new();
    pulldown_cmark::html::push_html(&mut written, events);
    written
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_link_and_a_picture_say_where_they_point() {
        let thing = |target: &str, thing: Option<&str>| Reference::Thing {
            target: target.to_string(),
            thing: thing.map(str::to_string),
        };
        assert_eq!(
            Reference::of("@clinic#svc-evening"),
            thing("clinic", Some("svc-evening"))
        );
        assert_eq!(Reference::of("@clinic"), thing("clinic", None));
        let picture = |view: &str, target: Option<&str>, focus: Option<&str>| Reference::Picture {
            view: view.to_string(),
            target: target.map(str::to_string),
            focus: focus.map(str::to_string),
        };
        assert_eq!(Reference::of("view:flow"), picture("flow", None, None));
        assert_eq!(
            Reference::of("view:map@clinic"),
            picture("map", Some("clinic"), None)
        );
        assert_eq!(
            Reference::of("view:neighbourhood@clinic#svc-evening"),
            picture("neighbourhood", Some("clinic"), Some("svc-evening"))
        );
        assert_eq!(Reference::of("https://example.org/a"), Reference::Web);
        assert_eq!(Reference::of("javascript:alert(1)"), Reference::Other);
    }

    #[test]
    fn a_document_is_read_with_the_line_of_each_pointer() {
        let text = "---\ntitle: Why\nview: flow of @clinic\n---\nThe [clinic](@clinic#a)\nmeets \
                    [a need](@clinic#b).\n\n![Flow](view:flow)\n";
        let read = read(text);
        assert_eq!(read.front.title.as_deref(), Some("Why"));
        assert_eq!(read.front.made_from(), Some("clinic"));
        let lines: Vec<(usize, Standing)> =
            read.pointers.iter().map(|p| (p.line, p.standing)).collect();
        assert_eq!(
            lines,
            [
                (5, Standing::Link),
                (6, Standing::Link),
                (8, Standing::Picture)
            ]
        );
    }

    #[test]
    fn html_a_person_wrote_is_shown_and_not_run() {
        let text = "<script>alert(1)</script>\n\nA [link](javascript:alert(1)) and <b>bold</b>.\n";
        let shown = html(text, &read(text), |_| {
            Found::Missing("not followed".to_string())
        });
        assert!(
            !shown.contains("<script") && !shown.contains("<b>"),
            "{shown}"
        );
        assert!(!shown.contains("href"), "{shown}");
        assert!(shown.contains("&lt;script&gt;"), "{shown}");
    }
}
