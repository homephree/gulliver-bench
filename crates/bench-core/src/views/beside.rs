//! The version a view is set beside: what it is compared with. Gulliver reads one version at a
//! time, so the other version is read first, as far as the view needs it, and kept while the
//! view is made from the version on screen.

use super::whole::{Whole, in_full};
use super::{Ask, Grid, Marking, Scene, Show, resolved};
use crate::Error;
use crate::compare::picture::Before;
use crate::compare::{Comparison, Said};
use crate::kernel::Kernel;
use crate::project::Project;
use crate::variant::Variant;
use bench_view::Graph;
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
        let (mut whole, mut picture) = (None, Default::default());
        let grid = match ask.view()?.show {
            Show::Grid(grid) => grid(kernel, &ask.target).ok(),
            _ => None,
        };
        if marking == Marking::Full {
            whole = in_full(kernel, &ask.target).ok();
            if let Show::Picture(_) = ask.view()?.show {
                picture = resolved(Scene::of(project, kernel, ask)?).unwrap_or_default();
            }
        }
        Ok(Beside {
            variant,
            marking,
            whole,
            said,
            picture,
            grid,
        })
    }

    /// Sets what the target's things say in this version beside what they say in the version on
    /// screen: `after`.
    pub fn comparison(&self, after: &Said) -> Comparison {
        Comparison::between(&self.said, after)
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
        let (graph, package) = self.picture;
        Before {
            graph,
            package,
            comparison,
            marking,
        }
    }
}
