//! The legend: what makes a model into a map a room can read (DESIGN.md §5.2), and the order its
//! text story is told in (§6.1). A project writes one as a file and names it in its project file:
//!
//! ```yaml
//! title: Corner Clinic, as a map
//! name: name                      # the property that is a thing's name
//! bands:                          # top to bottom; a class sits in the first band that lists it
//!   - title: People
//!     classes: [Population]
//! abreast: 6                      # how many things side by side before a band wraps into another row
//! links:                          # optional: the links the map draws, and what each is called on it
//!   realisedBy: rests on
//! ```
//!
//! A project that writes none still has a map: [`Legend::by_package`] makes its bands of the
//! schema's packages.
//!
//! Brought across from Gulliver Expert's `legend.rs`, less its colourings and states (DESIGN.md
//! §14). Nothing here knows a schema: another schema needs another legend, not new code.

use crate::Error;
use crate::library::NO_PACKAGE;
use crate::project::Project;
use crate::views::reshape::flat;
use bench_view::{Graph, Node};
use serde::Deserialize;
use std::collections::{BTreeMap, BTreeSet, HashMap};

/// A project's legend: how its map is laid out. It is read from the file the project names.
#[derive(Debug, Clone, Default, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct Legend {
    /// What the map is called.
    pub title: String,
    /// The property that is a thing's name.
    pub name: String,
    /// The bands, from the top of the map to the bottom.
    pub bands: Vec<Band>,
    /// How many things sit side by side in a band before it wraps into another row. 6 if not said.
    pub abreast: usize,
    /// A link's name, and what the map calls it. With none listed, every link between mapped things
    /// is drawn.
    pub links: BTreeMap<String, String>,
}

/// One band of a map: a row across it, holding the elements of some classes.
#[derive(Debug, Clone, Default, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct Band {
    /// What the band is called.
    pub title: String,
    /// The classes whose elements sit in the band, as the legend writes them.
    pub classes: Vec<String>,
}

/// A class as a legend may write it (`default:Service`, `Service`) and as a view names it: the last
/// part.
fn plain(class: &str) -> &str {
    class.rsplit([':', '#', '/']).next().unwrap_or(class)
}

impl Legend {
    /// Reads the project's legend.
    ///
    /// # Errors
    ///
    /// [`Error::Project`] when the project names no legend, which says how to have one, and when
    /// the legend cannot be read or has no bands. A map of a project with none goes by
    /// [`Legend::by_package`] instead.
    pub fn of(project: &Project) -> Result<Legend, Error> {
        let Some(file) = &project.legend else {
            return Err(Error::Project(format!(
                "this project names no legend. Write one, say `legend.yaml`, beside {}, and add \
                 `legend: legend.yaml` to the project file. The guide's topic `the-map` shows \
                 what a legend says.",
                project.shown(&project.file)
            )));
        };
        let shown = project.shown(file);
        let text = std::fs::read_to_string(file)
            .map_err(|e| Error::Project(format!("the legend {shown} cannot be read: {e}")))?;
        let mut legend: Legend = serde_saphyr::from_str(&text).map_err(|e| {
            Error::Project(format!(
                "{shown}: {e}\n\nA legend may say: title, name, bands (each with a title and \
                 classes), abreast, links."
            ))
        })?;
        if legend.bands.is_empty() {
            return Err(Error::Project(format!(
                "{shown} has no `bands:`, so there is nothing to put on its map"
            )));
        }
        if legend.name.is_empty() {
            legend.name = "name".into();
        }
        if legend.abreast == 0 {
            legend.abreast = 6;
        }
        if legend.title.is_empty() {
            legend.title = project.title.clone();
        }
        Ok(legend)
    }

    /// Makes a legend for a project that has written none: a band for each package that has
    /// things, holding the classes of those things. A package whose things point at another's
    /// more than they are pointed at stands above it, so the map reads the way the links run;
    /// packages that are level are in the order of their names, and things in no package last.
    pub fn by_package(graph: &Graph, package: &HashMap<String, String>, title: &str) -> Legend {
        let things = flat(graph.clone()).nodes;
        let of = |id: &str| package.get(id).map_or(NO_PACKAGE, String::as_str);
        let mut classes: BTreeMap<&str, BTreeSet<&str>> = BTreeMap::new();
        for thing in &things {
            if let Some(class) = thing.kind.as_deref() {
                classes.entry(of(&thing.id)).or_default().insert(class);
            }
        }
        // How far each package is pointed at, less how far it points: the lower, the higher up.
        let mut depth: BTreeMap<&str, i64> = BTreeMap::new();
        for link in &graph.links {
            let (from, to) = (of(&link.from), of(&link.to));
            if from != to {
                *depth.entry(from).or_default() -= 1;
                *depth.entry(to).or_default() += 1;
            }
        }
        let mut order: Vec<&str> = classes.keys().copied().collect();
        let depth_of = |name: &str| depth.get(name).copied().unwrap_or_default();
        order.sort_by_key(|name| (*name == NO_PACKAGE, depth_of(name), *name));
        let band = |name: &str| Band {
            title: name.to_string(),
            classes: classes[name].iter().map(ToString::to_string).collect(),
        };
        Legend {
            title: title.to_string(),
            name: "name".into(),
            bands: order.into_iter().map(band).collect(),
            abreast: 6,
            links: BTreeMap::new(),
        }
    }

    /// Which band a class sits in.
    pub fn band(&self, class: &str) -> Option<usize> {
        self.bands.iter().position(|band| {
            band.classes
                .iter()
                .any(|listed| plain(listed) == plain(class))
        })
    }

    /// What the legend calls a link, when it names it.
    pub fn words_for(&self, link: &str) -> Option<&str> {
        self.links.get(plain(link)).map(String::as_str)
    }

    /// The map: the things whose class the legend places, each in its band, the bands in the
    /// legend's order; the links the legend names, in its words. A link that runs up the page is
    /// placed as if it ran down, so the bands keep their order whichever way the model's links
    /// point.
    pub fn map(&self, graph: Graph) -> Graph {
        let mut bands: Vec<Vec<Node>> = vec![Vec::new(); self.bands.len()];
        let mut at: BTreeMap<String, usize> = BTreeMap::new();
        for node in flat(graph.clone()).nodes {
            if let Some(band) = node.kind.as_deref().and_then(|kind| self.band(kind)) {
                at.insert(node.id.clone(), band);
                bands[band].push(Node { tone: band, ..node });
            }
        }
        let links = graph
            .links
            .into_iter()
            .filter_map(|mut link| {
                let (from, to) = (*at.get(&link.from)?, *at.get(&link.to)?);
                if !self.links.is_empty() {
                    link.label = Some(self.links.get(plain(link.label.as_deref()?))?.clone());
                }
                link.back = from > to;
                Some(link)
            })
            .collect();
        let nodes = bands
            .into_iter()
            .enumerate()
            .filter(|(_, members)| !members.is_empty())
            .map(|(band, children)| Node {
                id: format!("band::{band}"),
                label: self.bands[band].title.clone(),
                tone: band,
                children,
                grouping: true,
                ..Default::default()
            })
            .collect();
        Graph {
            title: self.title.clone(),
            nodes,
            links,
        }
    }

    /// How a map's bands wrap: pairs of things, the first to sit in a row above the second. Within
    /// a band, things that are as deep along the band's own links (software, then the systems it is
    /// part of) are taken together, and each is put above the one `abreast` places after it. Every
    /// pair runs the way the band's links do, so the placer is never asked for a loop.
    pub fn rows(&self, map: &Graph) -> Vec<(String, String)> {
        let abreast = self.abreast.max(1);
        let mut pairs = Vec::new();
        for band in &map.nodes {
            let ids: Vec<&str> = band
                .children
                .iter()
                .map(|thing| thing.id.as_str())
                .collect();
            let inside: Vec<(&str, &str)> = map
                .links
                .iter()
                .filter(|link| {
                    link.from != link.to
                        && ids.contains(&link.from.as_str())
                        && ids.contains(&link.to.as_str())
                })
                .map(|link| (link.from.as_str(), link.to.as_str()))
                .collect();
            // How deep each thing is: the longest way to it along the band's links. A loop stops at
            // the band's size.
            let mut depth: BTreeMap<&str, usize> = ids.iter().map(|id| (*id, 0)).collect();
            for _ in 0..ids.len() {
                let mut moved = false;
                for (from, to) in &inside {
                    if depth[to] < depth[from] + 1 && depth[from] + 1 < ids.len() {
                        depth.insert(to, depth[from] + 1);
                        moved = true;
                    }
                }
                if !moved {
                    break;
                }
            }
            let mut levels: BTreeMap<usize, Vec<&str>> = BTreeMap::new();
            ids.iter()
                .for_each(|id| levels.entry(depth[id]).or_default().push(id));
            for level in levels.values() {
                pairs.extend(
                    level
                        .iter()
                        .zip(level.iter().skip(abreast))
                        .map(|(above, below)| (above.to_string(), below.to_string())),
                );
            }
        }
        pairs
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use bench_view::{Link, LinkKind};

    fn legend() -> Legend {
        Legend {
            bands: vec![
                Band {
                    title: "People".into(),
                    classes: vec!["Population".into()],
                },
                Band {
                    title: "Services".into(),
                    classes: vec!["default:Service".into()],
                },
                Band {
                    title: "Systems".into(),
                    classes: vec!["System".into()],
                },
            ],
            links: [
                ("serves".to_string(), "is for".to_string()),
                ("realisedBy".to_string(), "rests on".to_string()),
            ]
            .into(),
            abreast: 6,
            ..Default::default()
        }
    }

    fn thing(id: &str, kind: &str) -> Node {
        Node {
            id: id.into(),
            label: id.into(),
            kind: Some(kind.into()),
            ..Default::default()
        }
    }

    fn link(from: &str, name: &str, to: &str) -> Link {
        Link {
            kind: LinkKind::Reference,
            from: from.into(),
            to: to.into(),
            label: Some(name.into()),
            from_row: false,
            mark: None,
            back: false,
        }
    }

    #[test]
    fn a_map_has_the_legends_bands_in_its_order_and_only_what_it_places() {
        let graph = Graph {
            title: "m".into(),
            nodes: vec![
                thing("sys", "System"),
                thing("cost", "Cost"),
                thing("svc", "Service"),
                thing("old", "Population"),
            ],
            links: vec![
                link("svc", "serves", "old"),
                link("svc", "realisedBy", "sys"),
                link("svc", "ownedBy", "sys"),
                link("cost", "paysFor", "svc"),
            ],
        };
        let map = legend().map(graph);
        assert_eq!(
            map.nodes
                .iter()
                .map(|band| band.label.as_str())
                .collect::<Vec<_>>(),
            ["People", "Services", "Systems"]
        );
        assert_eq!(
            map.things()
                .iter()
                .map(|thing| thing.id.as_str())
                .collect::<Vec<_>>(),
            ["old", "svc", "sys"]
        );
        // The legend's words, only the links it names, and the one that runs up the page placed the
        // other way.
        let drawn: Vec<_> = map
            .links
            .iter()
            .map(|link| {
                (
                    link.from.as_str(),
                    link.label.as_deref().unwrap(),
                    link.to.as_str(),
                    link.back,
                )
            })
            .collect();
        assert_eq!(
            drawn,
            [
                ("svc", "is for", "old", true),
                ("svc", "rests on", "sys", false)
            ]
        );
    }

    #[test]
    fn a_long_band_wraps_into_rows_and_keeps_its_own_links_running_one_way() {
        let legend = Legend {
            abreast: 2,
            ..legend()
        };
        let nodes = (0..5)
            .map(|n| thing(&format!("s{n}"), "Service"))
            .chain([
                thing("a", "System"),
                thing("b", "System"),
                thing("c", "System"),
            ])
            .collect();
        let map = legend.map(Graph {
            title: "m".into(),
            nodes,
            links: vec![link("a", "realisedBy", "b")],
        });
        let pair = |a: &str, b: &str| (a.to_string(), b.to_string());
        // Five services, two abreast: three rows. Of the systems, b is below a already, so a and c
        // make one row.
        assert_eq!(
            legend.rows(&map),
            [pair("s0", "s2"), pair("s1", "s3"), pair("s2", "s4")]
        );
    }

    #[test]
    fn a_band_with_nothing_in_it_is_left_out_and_a_legend_with_no_links_draws_them_all() {
        let mut legend = legend();
        legend.links.clear();
        let map = legend.map(Graph {
            title: "m".into(),
            nodes: vec![thing("svc", "Service"), thing("sys", "System")],
            links: vec![link("svc", "ownedBy", "sys")],
        });
        assert_eq!(
            map.nodes
                .iter()
                .map(|band| band.id.as_str())
                .collect::<Vec<_>>(),
            ["band::1", "band::2"]
        );
        assert_eq!(map.links[0].label.as_deref(), Some("ownedBy"));
    }
}
