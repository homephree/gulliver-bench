//! Colouring a picture: giving every thing a tone of the theme, and saying what each tone in use
//! stands for.

use super::Key;
use crate::Error;
use crate::kernel::Kernel;
use crate::library::{Kind, NO_PACKAGE, Parts, Target};
use crate::project::Project;
use bench_view::{Graph, Node};
use std::collections::{BTreeSet, HashMap};

/// The tone of a container whose things are not all one colour.
const PLAIN: usize = 7;

/// The names things are coloured by. A name's tone is its place among them, and a thing with none
/// of them has the tone after the last.
struct Palette {
    names: Vec<String>,
    /// What the key calls the things that have none of the names.
    other: &'static str,
}

impl Palette {
    /// Returns the tone of a thing with this name, or with none.
    fn tone(&self, name: Option<&String>) -> usize {
        name.and_then(|name| self.names.iter().position(|known| known == name))
            .unwrap_or(self.names.len())
    }

    /// Colours every thing by its name in `name_of`, which is by the thing's id, and returns what
    /// each tone in use stands for.
    fn paint(&self, graph: &mut Graph, name_of: &HashMap<String, String>) -> Vec<Key> {
        let used = toned(graph, &|node| self.tone(name_of.get(&node.id)));
        let name = |tone: usize| self.names.get(tone).map_or(self.other, String::as_str);
        used.into_iter()
            .map(|tone| Key::of(tone, name(tone).to_string()))
            .collect()
    }
}

/// Colours every thing by its name in `name_of` (its package, or its class), which is by the
/// thing's id. The names take the tones in name order, so a name has the same colour in every view
/// that is coloured this way. Returns what each colour in use stands for.
pub fn by_name(graph: &mut Graph, name_of: &HashMap<String, String>) -> Vec<Key> {
    let names: BTreeSet<&String> = name_of.values().collect();
    let palette = Palette {
        names: names.into_iter().cloned().collect(),
        other: NO_PACKAGE,
    };
    palette.paint(graph, name_of)
}

/// Colours every thing by the file that says it, and returns what each colour in use stands for.
///
/// # Errors
///
/// [`Error::NotFound`] when the target is not on the library, and [`Error::Project`] when Gulliver
/// cannot read it.
pub fn by_file(
    project: &Project,
    kernel: &mut Kernel,
    target: &Target,
    graph: &mut Graph,
) -> Result<Vec<Key>, Error> {
    let said = said_in(project, kernel, target)?;
    // The files take the tones in the order Gulliver reads them.
    let mut files: Vec<String> = Vec::new();
    for (_, file) in &said {
        if !files.contains(file) {
            files.push(file.clone());
        }
    }
    let palette = Palette {
        names: files,
        other: "File not known",
    };
    Ok(palette.paint(graph, &said.into_iter().collect()))
}

/// Gives every thing the tone `of` says, and every grouping the tone its things share, or a plain
/// one if they differ. The answer is the tones in use.
fn toned(graph: &mut Graph, of: &dyn Fn(&Node) -> usize) -> BTreeSet<usize> {
    fn paint(
        node: &mut Node,
        of: &dyn Fn(&Node) -> usize,
        seen: &mut BTreeSet<usize>,
    ) -> BTreeSet<usize> {
        let mut within = BTreeSet::new();
        for child in &mut node.children {
            within.extend(paint(child, of, seen));
        }
        if node.grouping {
            node.tone = if within.len() == 1 {
                *within.iter().next().unwrap_or(&PLAIN)
            } else {
                PLAIN
            };
        } else {
            node.tone = of(node);
            seen.insert(node.tone);
            within.insert(node.tone);
        }
        within
    }
    let mut seen = BTreeSet::new();
    for node in &mut graph.nodes {
        paint(node, of, &mut seen);
    }
    seen
}

/// The query that gives each thing of a target with the part of the library that declares it.
fn declared(kind: Kind) -> &'static str {
    match kind {
        Kind::Schema => "SELECT ?thing ?g WHERE { GRAPH ?g { ?thing a rdfs:Class } }",
        Kind::Model => "SELECT ?thing ?g WHERE { GRAPH ?g { ?thing a ?class } }",
    }
}

/// Finds which file says each thing of a target: each thing's id with a file that declares it, as
/// the project shows it, in the order Gulliver reads the files. A thing declared in several is
/// listed for each, and the last is the one that counts.
fn said_in(
    project: &Project,
    kernel: &mut Kernel,
    target: &Target,
) -> Result<Vec<(String, String)>, Error> {
    let table = kernel.select(target, declared(target.kind))?;
    let mut parts = Parts::default();
    let mut said = Vec::new();
    for row in table.rows {
        let mut cells = row.into_iter();
        let (Some(Some(thing)), Some(Some(part))) = (cells.next(), cells.next()) else {
            continue;
        };
        if let Some(file) = parts.file(project, kernel, &part) {
            said.push((thing, file));
        }
    }
    Ok(said)
}

#[cfg(test)]
mod tests {
    use super::super::reshape::by_class;
    use super::super::sample::small;
    use super::*;

    #[test]
    fn a_grouping_takes_the_tone_its_things_share() {
        let mut graph = by_class(small());
        let seen = toned(&mut graph, &|node| if node.id == "p2" { 3 } else { 1 });
        let tone = |id: &str| graph.nodes.iter().find(|node| node.id == id).unwrap().tone;
        assert_eq!(
            (tone("class::Programme"), tone("class::Project")),
            (1, PLAIN),
            "one colour inside, that colour; two, a plain one"
        );
        assert_eq!(seen.into_iter().collect::<Vec<_>>(), [1, 3]);
    }
}
