//! The overview: everything in a schema or a model as tiles, to find a way into something large.

use super::controls::{Colour, Group, Setting};
use super::{Scene, Show, View};
use crate::Error;
use crate::library::Kind;
use bench_view::{Graph, Layout};

/// The overview's row of the catalogue.
pub static VIEW: View = View {
    name: "overview",
    title: "Overview",
    of: &[Kind::Schema, Kind::Model],
    about: "Everything as tiles, to find a way into something large.",
    focus: false,
    controls: &[
        Setting::Group(Group::Package),
        Setting::Colour(Colour::Usual),
    ],
    show: Show::Picture(resolve),
};

/// Resolves the view: every thing as a box with no rows, packed, and no links.
fn resolve(scene: &mut Scene) -> Result<Graph, Error> {
    scene.options.rows = false;
    scene.options.layout = Layout::Packed;
    let all = scene.everything()?;
    Ok(Graph {
        links: Vec::new(),
        ..all
    })
}
