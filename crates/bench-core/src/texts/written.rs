//! A text of a schema or model written as Markdown: what a document starts from (DESIGN.md
//! §6.2), and what `render` writes of a view that is words. Every name is a link to the thing,
//! `[Evening clinic](@corner-clinic#svc-evening)`, so the document goes on pointing at the model.

use crate::kernel::short;
use crate::library::Target;
use crate::views::{Text, TextLine, TextLink, TextSection, TextThing};
use bench_view::Change;
use std::collections::HashSet;

/// Writes words so that Markdown reads them as words and not as marks of its own.
fn plain(words: &str) -> String {
    let mut written = String::with_capacity(words.len());
    for character in words.chars() {
        if matches!(character, '\\' | '[' | ']' | '*' | '_' | '`' | '<' | '#') {
            written.push('\\');
        }
        written.push(character);
    }
    written.replace('\n', " ")
}

/// Writes a link to a thing of a schema or model: its name, and its id after the `@`.
pub fn link(target_id: &str, id: &str, name: &str) -> String {
    format!("[{}](@{target_id}#{})", plain(name), short(id))
}

/// What a text is written from: the target's id, and which things are its own and so can be
/// linked to.
pub struct Writer<'a> {
    target_id: &'a str,
    own: HashSet<&'a str>,
}

impl<'a> Writer<'a> {
    /// Returns what writes a text of `target`, given every section the text has.
    pub fn of(target: &'a Target, sections: &'a [TextSection]) -> Writer<'a> {
        let things = sections.iter().flat_map(|section| &section.things);
        Writer {
            target_id: &target.id,
            own: things.map(|thing| thing.id.as_str()).collect(),
        }
    }

    /// Writes a thing's name: a link where the thing is of this text, and its name alone where
    /// it is of another schema or model.
    fn name(&self, id: &str, name: &str) -> String {
        if self.own.contains(id) {
            link(self.target_id, id, name)
        } else {
            plain(name)
        }
    }

    /// Writes one property of a thing as an item of a list.
    fn line(&self, line: &TextLine) -> String {
        let value = match &line.to {
            Some(to) => self.name(to, &line.value),
            None => plain(&line.value),
        };
        format!("- {}: {value}\n", plain(&line.name))
    }

    /// Writes one link of a thing as a sentence.
    fn sentence(&self, link: &TextLink) -> String {
        format!("- {} {}\n", link.words, self.name(&link.to, &link.to_name))
    }

    /// Writes one thing: its name as a heading, what kind of thing it is, what it says, and its
    /// links. What a comparison lists as removed is left out: a document is of what is there.
    fn thing(&self, thing: &TextThing) -> String {
        let there = |change: &Option<Change>| *change != Some(Change::Removed);
        let class = thing
            .class
            .iter()
            .map(|class| format!("{}\n\n", plain(class)));
        let says = thing.says.iter().filter(|line| there(&line.change));
        let links = thing.links.iter().filter(|link| there(&link.change));
        let says = says.map(|line| self.line(line));
        let links = links.map(|link| self.sentence(link));
        let listed: String = says.chain(links).collect();
        let listed = if listed.is_empty() {
            listed
        } else {
            format!("{listed}\n")
        };
        let name = self.name(&thing.id, &thing.name);
        format!("### {name}\n\n{}{listed}", class.collect::<String>())
    }

    /// Writes one section: its title as a heading, then each of its things that is there.
    pub fn section(&self, section: &TextSection) -> String {
        let there = |thing: &&TextThing| thing.change != Some(Change::Removed);
        let things = section.things.iter().filter(there);
        let things: String = things.map(|thing| self.thing(thing)).collect();
        format!("## {}\n\n{things}", plain(&section.title))
    }
}

/// Writes a whole text as Markdown, section by section.
pub fn markdown(target: &Target, text: &Text) -> String {
    let writer = Writer::of(target, &text.sections);
    let sections = text.sections.iter();
    sections.map(|section| writer.section(section)).collect()
}
