//! A budget on what is drawn (DESIGN.md §5.6). A picture is drawn for a person to read, and one
//! with a thousand links is not read. So a picture counts what it is about to place, and over the
//! budget it is not drawn as it stands:
//!
//! - it is **folded**: every container is drawn shut, as one box that says how many it holds;
//! - where that is still too much, or there is nothing to shut, it is **listed**: its things as
//!   tables, each with how many links go in and out, for a person to pick one and look around it.
//!
//! A person who says which containers to shut, or that none is to be, is given what they ask for,
//! whatever its size. The limits are [`BUDGET`], here and nowhere else, and `views` reports them.

use super::reshape;
use super::{TableOf, TableRow, Tables, Versions};
use bench_view::{Graph, Options, compose};
use serde::Serialize;
use std::collections::{BTreeMap, HashMap};
use ts_rs::TS;

/// How much a picture may hold before it is folded or listed.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, TS)]
#[ts(export_to = "answers.ts")]
pub struct Budget {
    /// The most boxes a picture is drawn with.
    pub things: usize,
    /// The most links a picture is drawn with. Links are what make a picture hard to read, so
    /// this is the smaller.
    pub links: usize,
}

/// The budget of every picture.
pub const BUDGET: Budget = Budget {
    things: 400,
    links: 150,
};

/// What was done with a picture that was over the budget.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, TS)]
#[serde(rename_all = "lowercase")]
#[ts(export_to = "answers.ts", rename_all = "lowercase")]
pub enum Kept {
    /// Drawn with every container shut.
    Folded,
    /// Not drawn: its things are listed instead.
    Listed,
}

/// What a view says when its picture was over the budget.
#[derive(Debug, Clone, Serialize, TS)]
#[ts(export_to = "answers.ts")]
pub struct Over {
    /// How many boxes there are to draw, with nothing shut.
    pub things: usize,
    /// How many links there are to draw, with nothing shut.
    pub links: usize,
    /// What was done about it.
    pub kept: Kept,
    /// The same as a line for a person, with what they can do.
    pub says: String,
}

/// How many boxes and links a picture is about to place.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct Count {
    things: usize,
    links: usize,
}

impl Count {
    /// Counts what would be placed of a graph: every box that is a thing or is drawn shut, and
    /// every link the picture's options have drawn.
    fn of(graph: &Graph, options: &Options) -> Count {
        let mut things = 0;
        graph.walk(&mut |node| {
            things += usize::from(!node.grouping || node.children.is_empty());
        });
        Count {
            things,
            links: compose::drawn(graph, options).len(),
        }
    }

    /// Whether this much is within the budget.
    fn fits(self) -> bool {
        self.things <= BUDGET.things && self.links <= BUDGET.links
    }

    /// Says what was done with a picture of this much.
    fn over(self, kept: Kept) -> Over {
        let Count { things, links } = self;
        let size = format!("{things} things and {links} links");
        let says = match kept {
            Kept::Folded => format!(
                "Folded: {size} are more than a picture is read with, so each group is drawn \
                 shut. Open one, or draw all of it."
            ),
            Kept::Listed => format!(
                "Listed, not drawn: {size} are more than a picture is read with. Select one and \
                 look around it, or draw all of it."
            ),
        };
        Over {
            things,
            links,
            kept,
            says,
        }
    }
}

/// A picture, held to the budget.
pub enum Held {
    /// To be drawn: the graph to place, the containers that are shut in it, and what was done to
    /// it if it was over the budget.
    Drawn {
        /// What to place.
        graph: Graph,
        /// The ids of the containers drawn shut.
        shut: Vec<String>,
        /// What was done, where the picture was over the budget.
        over: Option<Over>,
    },
    /// Too much to draw even folded: the graph, to be listed instead, and why.
    Listed {
        /// What there was to draw.
        graph: Graph,
        /// Why it is not drawn.
        over: Over,
    },
}

/// What a picture is asked to be: what the person said of its containers, how it is to be
/// placed and drawn, and every container it has.
pub struct Asked<'a> {
    /// The containers the person asked to have shut. With nothing said, the view chooses.
    pub shut: Option<&'a [String]>,
    /// How the picture is to be placed and drawn, which says which links are.
    pub options: &'a Options,
    /// The ids of every container of the graph.
    pub containers: &'a [String],
}

impl Asked<'_> {
    /// Returns what the person said of this picture's containers: which to shut, or that none
    /// is to be. Containers named that this picture has none of were said of another picture
    /// (the same things grouped another way), and say nothing of this one.
    fn said(&self) -> Option<&[String]> {
        let of_this = |shut: &&[String]| {
            shut.is_empty() || shut.iter().any(|id| self.containers.contains(id))
        };
        self.shut.filter(of_this)
    }
}

/// Holds a picture to the budget. What a person asked to have shut is drawn so, whatever its
/// size; with nothing said, the picture is drawn open if it fits, folded if that fits, and
/// otherwise listed.
pub fn held(graph: Graph, asked: &Asked) -> Held {
    let (options, containers) = (asked.options, asked.containers);
    if let Some(shut) = asked.said() {
        return Held::Drawn {
            graph: reshape::collapsed(graph, shut),
            shut: shut.to_vec(),
            over: None,
        };
    }
    let open = Count::of(&graph, options);
    if open.fits() {
        return Held::Drawn {
            graph,
            shut: Vec::new(),
            over: None,
        };
    }
    let folded = reshape::collapsed(graph.clone(), containers);
    if !containers.is_empty() && Count::of(&folded, options).fits() {
        Held::Drawn {
            graph: folded,
            shut: containers.to_vec(),
            over: Some(open.over(Kept::Folded)),
        }
    } else {
        Held::Listed {
            graph,
            over: open.over(Kept::Listed),
        }
    }
}

/// What a listing is of: the view, the target, and how its things are gathered.
pub struct Listing<'a> {
    /// The target that was asked about.
    pub target: String,
    /// The view's name, as `views` gives it.
    pub view: &'static str,
    /// What the view is of, for a person to read.
    pub title: String,
    /// What a row is, as a word: `class` or `element`.
    pub row: &'static str,
    /// What each thing is listed under, by the thing's id: its package or its class.
    pub under: &'a HashMap<String, String>,
}

impl Listing<'_> {
    /// Lists a picture that is too much to draw: its things, a table for each package or class,
    /// each thing with how many links go into it and out of it.
    pub fn of(self, graph: &Graph, over: Over) -> Tables {
        let (mut into, mut out_of) = (HashMap::new(), HashMap::new());
        for link in &graph.links {
            *into.entry(link.to.as_str()).or_insert(0usize) += 1;
            *out_of.entry(link.from.as_str()).or_insert(0usize) += 1;
        }
        let links = |count: &HashMap<&str, usize>, id: &str| {
            let count = count.get(id).copied().unwrap_or(0);
            count.to_string()
        };
        let mut tables: BTreeMap<&str, Vec<TableRow>> = BTreeMap::new();
        for thing in graph.things() {
            let under = self.under.get(&thing.id).map_or("Other", String::as_str);
            tables.entry(under).or_default().push(TableRow {
                id: thing.id.clone(),
                name: thing.label.clone(),
                cells: vec![links(&into, &thing.id), links(&out_of, &thing.id)],
                change: None,
                was: Vec::new(),
                was_name: None,
            });
        }
        let table = |(name, mut rows): (&str, Vec<TableRow>)| {
            rows.sort_by(|a, b| a.name.cmp(&b.name));
            TableOf {
                name: name.to_string(),
                id: None,
                columns: vec!["Links in".to_string(), "Links out".to_string()],
                rows,
                change: None,
            }
        };
        Tables {
            target: self.target,
            view: self.view,
            title: self.title,
            row: self.row,
            tables: tables.into_iter().map(table).collect(),
            over: Some(over),
            versions: Versions::default(),
            selected: None,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use bench_view::{Link, LinkKind, Node};

    /// A graph of `groups` packages, each holding `each` things, every thing linked to the next.
    fn graph(groups: usize, each: usize) -> (Graph, Vec<String>) {
        let thing = |id: String| Node {
            label: id.clone(),
            id,
            ..Node::default()
        };
        let package = |group: usize| Node {
            id: format!("package::{group}"),
            grouping: true,
            children: (0..each)
                .map(|n| thing(format!("t{}", group * each + n)))
                .collect(),
            ..Node::default()
        };
        let link = |n: usize| Link {
            kind: LinkKind::Relationship,
            from: format!("t{n}"),
            to: format!("t{}", n + 1),
            label: None,
            from_row: false,
            mark: None,
            back: false,
        };
        let graph = Graph {
            nodes: (0..groups).map(package).collect(),
            links: (0..groups * each - 1).map(link).collect(),
            ..Graph::default()
        };
        let containers = (0..groups).map(|n| format!("package::{n}")).collect();
        (graph, containers)
    }

    /// What is asked of a picture drawn the usual way.
    fn asked<'a>(shut: Option<&'a [String]>, containers: &'a [String]) -> Asked<'a> {
        static USUAL: std::sync::LazyLock<Options> = std::sync::LazyLock::new(Options::default);
        Asked {
            shut,
            options: &USUAL,
            containers,
        }
    }

    #[test]
    fn a_picture_within_the_budget_is_drawn_as_it_stands() {
        let (small, containers) = graph(3, 10);
        let Held::Drawn { shut, over, .. } = held(small, &asked(None, &containers)) else {
            panic!("a small picture was listed");
        };
        assert!(shut.is_empty() && over.is_none());
    }

    #[test]
    fn a_picture_over_the_budget_is_folded_and_says_so() {
        let (large, containers) = graph(8, 40);
        let Held::Drawn { graph, shut, over } = held(large, &asked(None, &containers)) else {
            panic!("a picture that folds was listed");
        };
        let over = over.expect("a folded picture says it was");
        assert_eq!(
            (over.things, over.links, over.kept),
            (320, 319, Kept::Folded)
        );
        assert_eq!(shut, containers);
        // Eight boxes, and one link between each two packages that anything links.
        let folded = Count::of(&graph, &Options::default());
        assert_eq!((folded.things, folded.links), (8, 7));
    }

    #[test]
    fn what_a_person_asks_for_is_drawn_whatever_its_size() {
        let (large, containers) = graph(8, 40);
        let Held::Drawn { graph, shut, over } = held(large, &asked(Some(&[]), &containers)) else {
            panic!("what was asked for was listed");
        };
        assert!(shut.is_empty() && over.is_none());
        assert_eq!(Count::of(&graph, &Options::default()).links, 319);
    }

    #[test]
    fn containers_of_another_picture_say_nothing_of_this_one() {
        let (large, containers) = graph(8, 40);
        let elsewhere = ["class::Service".to_string()];
        let Held::Drawn { shut, over, .. } = held(large, &asked(Some(&elsewhere), &containers))
        else {
            panic!("a picture that folds was listed");
        };
        assert!(over.is_some());
        assert_eq!(shut, containers);
    }

    #[test]
    fn a_picture_with_nothing_to_shut_is_listed_with_each_things_links() {
        let (large, _) = graph(8, 40);
        let flat = reshape::flat(large);
        let Held::Listed { graph, over } = held(flat, &asked(None, &[])) else {
            panic!("a picture with nothing to shut was drawn");
        };
        assert_eq!(over.kept, Kept::Listed);
        let under = HashMap::from([("t0".to_string(), "First".to_string())]);
        let listing = Listing {
            target: "model:@large".to_string(),
            view: "flow",
            title: "Flow of large".to_string(),
            row: "element",
            under: &under,
        };
        let tables = listing.of(&graph, over);
        let names: Vec<&str> = tables
            .tables
            .iter()
            .map(|table| table.name.as_str())
            .collect();
        assert_eq!(names, ["First", "Other"]);
        assert_eq!(tables.tables[0].rows[0].cells, ["0", "1"]);
        assert_eq!(tables.tables[1].rows.len(), 319);
    }
}
