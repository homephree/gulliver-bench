//! The version a view is set beside: what it is compared with. Gulliver reads one version at a
//! time, so the other version is read first, as far as the view needs it, and kept while the
//! view is made from the version on screen.

use super::whole::Whole;
use super::{Ask, Chosen, Grid, Marking, Scene, Show, everything, resolved};
use crate::Error;
use crate::compare::picture::Before;
use crate::compare::{Comparison, Said};
use crate::kernel::Kernel;
use crate::project::Project;
use crate::variant::Variant;
use bench_view::{Graph, Node};
use std::collections::HashMap;

/// The version a view is set beside, read as far as the view needs it.
pub struct Beside {
    /// Which version it is.
    pub variant: Variant,
    /// How much of the difference the view is to show.
    pub marking: Marking,
    /// Everything in the target as that version has it. `None` when it has no such target.
    whole: Option<Whole>,
    /// What the target's things say there. Nothing, when it has no such target.
    said: Said,
    /// A picture's view as that version resolves it, with the package of each of its things.
    /// Empty for a view that is not a picture, and when that version has nothing for the view to
    /// start from.
    picture: (Graph, HashMap<String, String>),
    /// A grid as that version shows it. `None` for a view that is not a grid, and when that
    /// version has no such target.
    grid: Option<Grid>,
    /// What the view's selection keeps in that version, when the view has one. A selection that
    /// cannot be read there keeps nothing.
    kept: Option<Chosen>,
}

impl Beside {
    /// Reads the target a view is of as another version has it. `kernel` is Gulliver reading
    /// that version. Signs need only what its things say; a comparison in full needs the view
    /// itself as that version shows it, for what was removed. A grid is needed either way: its
    /// cells stand for no one thing, and are compared as cells.
    ///
    /// # Errors
    ///
    /// [`Error::NotFound`] when there is no such view.
    pub fn read(
        project: &Project,
        kernel: &mut Kernel,
        ask: &Ask,
        (variant, marking): (Variant, Marking),
    ) -> Result<Beside, Error> {
        // A target that version does not have shows nothing there, which is not a failure.
        let said = Said::of(kernel, &ask.target).unwrap_or_default();
        let read = |kernel: &mut Kernel| ask.kept(kernel).ok().flatten().unwrap_or_default();
        let kept = ask.select.as_ref().map(|_| read(kernel));
        let (mut whole, mut picture) = (None, Default::default());
        let all = |kernel: &mut Kernel| everything(kernel, &ask.target, kept.as_ref()).ok();
        let grid = match ask.view()?.show {
            Show::Grid(grid) => all(kernel).map(|whole| grid(&whole, &ask.target)),
            _ => None,
        };
        if marking == Marking::Full {
            whole = all(kernel);
            if let Show::Picture(_) = ask.view()?.show {
                let scene = Scene::of(project, kernel, ask)?.of_only(kept.clone());
                picture = resolved(scene).unwrap_or_default();
            }
        }
        Ok(Beside {
            variant,
            marking,
            whole,
            said,
            picture,
            grid,
            kept,
        })
    }

    /// Sets what the target's things say in this version beside what they say in the version on
    /// screen: `after`. Of a selection, only the things it keeps in either version are compared:
    /// `kept` is what it keeps in the version on screen.
    pub fn comparison(&self, after: &Said, kept: Option<&Chosen>) -> Comparison {
        let comparison = Comparison::between(&self.said, after);
        let held =
            |kept: &Option<Chosen>, id: &str| kept.as_ref().is_some_and(|kept| kept.holds(id));
        match kept {
            Some(now) => comparison.only(|id| now.holds(id) || held(&self.kept, id)),
            None => comparison,
        }
    }

    /// Returns everything in the target as this version has it. `None` when it has no such
    /// target.
    pub fn whole(&self) -> Option<&Whole> {
        self.whole.as_ref()
    }

    /// Returns a grid as this version shows it. `None` for a view that is not a grid, and when
    /// this version has no such target.
    pub fn grid(&self) -> Option<&Grid> {
        self.grid.as_ref()
    }

    /// Returns what a picture is compared against: its view as this version resolves it.
    pub fn picture(self, comparison: Comparison) -> Before {
        let marking = self.marking;
        let (mut graph, package) = self.picture;
        under_new_ids(&mut graph.nodes, &comparison);
        for link in &mut graph.links {
            link.from = comparison.now(&link.from).to_string();
            link.to = comparison.now(&link.to).to_string();
        }
        let package = package.into_iter();
        let package = package.map(|(id, package)| (comparison.now(&id).to_string(), package));
        let package = package.collect();
        Before {
            graph,
            package,
            comparison,
            marking,
        }
    }
}

/// Writes the boxes of the earlier version's picture under the ids their things have now, so that
/// a thing renamed since is drawn once and the links with it are seen to be the same links.
fn under_new_ids(nodes: &mut [Node], comparison: &Comparison) {
    for node in nodes {
        node.id = comparison.now(&node.id).to_string();
        under_new_ids(&mut node.children, comparison);
    }
}
