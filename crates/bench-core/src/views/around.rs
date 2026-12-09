//! Around a class: one class of a schema, what it refers to and what refers to it.

use super::controls::{Colour, Setting};
use super::{Scene, Show, View, reshape};
use crate::Error;
use crate::library::Kind;
use bench_view::{Direction, Graph, Layout, LinkKind};

/// The row of the catalogue for the view around a class.
pub static VIEW: View = View {
    name: "around",
    title: "Around a class",
    of: &[Kind::Schema],
    about: "One class, what it refers to and what refers to it.",
    focus: true,
    controls: &[
        Setting::Depth(1),
        Setting::Colour(Colour::Usual),
        Setting::Layout(Layout::Layered),
        Setting::Direction(Direction::Right),
        Setting::Properties(true),
        Setting::Links(true),
        Setting::Names(true),
    ],
    show: Show::Picture(resolve),
};

/// Resolves the view: the class in focus and what is within reach of it. `extends` is always
/// followed and drawn; references are followed only where they are drawn.
fn resolve(scene: &mut Scene) -> Result<Graph, Error> {
    scene.options.extends = true;
    let references = scene.options.references;
    let all = scene.everything()?;
    let follow = |kind: LinkKind| kind == LinkKind::Extends || references;
    reshape::around(all, scene.focus("class")?, scene.settings.depth, &|link| {
        follow(link.kind)
    })
}
