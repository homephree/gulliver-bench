//! The map: a model's elements in bands a room can read, top to bottom. The project's legend
//! (`legend.rs`) says which class sits in which band; with none, the bands are the packages.

use super::controls::Setting;
use super::{Key, Scene, Show, View};
use crate::Error;
use crate::legend::Legend;
use crate::library::Kind;
use bench_view::{Direction, Graph};

/// The map's row of the catalogue.
pub static VIEW: View = View {
    name: "map",
    title: "Map",
    of: &[Kind::Model],
    about: "Elements in bands a room can read, top to bottom. The project's legend says which \
            class sits in which band; with no legend, the bands are the packages.",
    focus: false,
    controls: &[Setting::Names(true)],
    show: Show::Picture(resolve),
};

/// Resolves the view: the elements the legend places, each in its band, the bands in the legend's
/// order down the page. A map colours its things by band, and its key is the bands.
fn resolve(scene: &mut Scene) -> Result<Graph, Error> {
    let (legend, all) = if scene.project.legend.is_some() {
        let legend = Legend::of(scene.project)?;
        let all = scene.everything_named_by(&legend.name)?;
        (legend, all)
    } else {
        let all = scene.everything()?;
        let legend = Legend::by_package(&all, &scene.package, &scene.project.title);
        (legend, all)
    };
    let bands = legend.bands.iter().enumerate();
    scene.key = Some(
        bands
            .map(|(band, of)| Key::of(band, of.title.clone()))
            .collect(),
    );
    let map = legend.map(all);
    scene.options.rows = false;
    scene.options.direction = Direction::Down;
    scene.options.order = (0..legend.bands.len())
        .map(|band| format!("band::{band}"))
        .collect();
    scene.options.before = legend.rows(&map);
    Ok(map)
}
