//! The class map: a schema's classes as boxes with their properties, and the links between them.

use super::controls::{Colour, Group, Setting};
use super::{Scene, Show, View};
use crate::Error;
use crate::library::Kind;
use bench_view::{Direction, Graph, Layout};

/// The class map's row of the catalogue.
pub static VIEW: View = View {
    name: "class-map",
    title: "Class map",
    of: &[Kind::Schema],
    about: "Classes as boxes with their properties, and the links between them.",
    focus: false,
    controls: &[
        Setting::Group(Group::Package),
        Setting::Colour(Colour::Usual),
        Setting::Layout(Layout::Layered),
        Setting::Direction(Direction::Down),
        Setting::Properties(true),
        Setting::Links(true),
        Setting::Extends(false),
        Setting::Names(true),
    ],
    show: Show::Picture(resolve),
};

/// Resolves the view: everything in the schema, as it is.
fn resolve(scene: &mut Scene) -> Result<Graph, Error> {
    scene.everything()
}
