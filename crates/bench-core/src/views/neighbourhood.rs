//! The neighbourhood: one element of a model and what is linked to it, a step at a time.

use super::controls::{Colour, Setting};
use super::{Scene, Show, View, reshape};
use crate::Error;
use crate::library::Kind;
use bench_view::{Direction, Graph, Layout};

/// The neighbourhood's row of the catalogue.
pub static VIEW: View = View {
    name: "neighbourhood",
    title: "Neighbourhood",
    of: &[Kind::Model],
    about: "One element and what is linked to it, a step at a time.",
    focus: true,
    controls: &[
        Setting::Depth(1),
        Setting::Colour(Colour::Usual),
        Setting::Layout(Layout::Layered),
        Setting::Direction(Direction::Right),
        Setting::Properties(true),
        Setting::Names(true),
    ],
    show: Show::Picture(resolve),
};

/// Resolves the view: the element in focus and what is within reach of it, along any link.
fn resolve(scene: &mut Scene) -> Result<Graph, Error> {
    let all = scene.everything()?;
    reshape::around(all, scene.focus("element")?, scene.settings.depth, &|_| {
        true
    })
}
