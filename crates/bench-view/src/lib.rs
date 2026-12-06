//! The view engine (DESIGN.md §5.1): view data, composed into an ELK graph, placed by ELK, drawn as
//! SVG. Brought across from Gulliver Expert's `expert-view` as it was.
//!
//! Nothing here knows Gulliver, RDF or a file: `bench-core` resolves a view into view data and this
//! crate does the rest, so a picture is plain data until the last step and can be tested before it
//! is drawn.
//!
//! ```text
//! view data ──compose──▶ ELK graph ──place──▶ placed scene ──draw──▶ SVG
//! data.rs                compose.rs           place.rs               draw.rs
//! ```

pub mod compose;
pub mod data;
pub mod draw;
pub mod place;

pub use compose::Options;
pub use data::{Graph, Link, LinkKind, Mark, Node, Row};
pub use place::{ElkRs, Placed, Placer, Shape};

/// The whole pipeline, with the placer that is linked in.
pub fn placed(graph: &Graph, options: &Options) -> Result<Placed, String> {
    let elk = compose::graph(graph, options);
    let positions = ElkRs.place(&elk)?;
    Ok(place::scene(&positions, graph, options))
}
