//! The flow: a model's elements along the direction of their links.

use super::controls::{Colour, Group, Setting};
use super::{Scene, Show, View};
use crate::Error;
use crate::library::Kind;
use bench_view::{Direction, Graph, Layout};

/// The flow's row of the catalogue.
pub static VIEW: View = View {
    name: "flow",
    title: "Flow",
    of: &[Kind::Model],
    about: "Elements along the direction of their links.",
    focus: false,
    controls: &[
        Setting::Group(Group::Package),
        Setting::Colour(Colour::Usual),
        Setting::Layout(Layout::Layered),
        Setting::Direction(Direction::Down),
        Setting::Properties(false),
        Setting::Links(true),
        Setting::Names(true),
    ],
    show: Show::Picture(resolve),
};

/// Resolves the view: everything in the model, as it is.
fn resolve(scene: &mut Scene) -> Result<Graph, Error> {
    scene.everything()
}
