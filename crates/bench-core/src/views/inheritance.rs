//! Inheritance: which class of a schema is a kind of which.

use super::controls::{Colour, Group, Setting};
use super::{Scene, Show, View};
use crate::Error;
use crate::library::Kind;
use bench_view::{Direction, Graph, Layout};

/// Inheritance's row of the catalogue.
pub static VIEW: View = View {
    name: "inheritance",
    title: "Inheritance",
    of: &[Kind::Schema],
    about: "Which class is a kind of which.",
    focus: false,
    controls: &[
        Setting::Group(Group::Nothing),
        Setting::Colour(Colour::Usual),
        Setting::Layout(Layout::Layered),
        Setting::Direction(Direction::Right),
    ],
    show: Show::Picture(resolve),
};

/// Resolves the view: every class, with `extends` drawn and nothing else.
fn resolve(scene: &mut Scene) -> Result<Graph, Error> {
    scene.options.extends = true;
    scene.options.references = false;
    scene.options.rows = false;
    scene.everything()
}
