//! The placer: an ELK graph in, the same graph with positions out. One trait, so the layout engine
//! can be changed without anything else knowing (DESIGN.md §5.1). Then the placed graph and the
//! view data together give a scene: plain shapes with absolute positions, each knowing what it
//! stands for.

use super::compose::{self, Options};
use super::data::{Change, Graph, Link, LinkKind, Mark, Node};
use serde::Serialize;
use serde_json::Value;
use std::collections::HashMap;

/// The layout engine could not place a view. The text is the engine's own.
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
#[error("the layout engine could not place the view: {0}")]
pub struct LayoutError(pub String);

/// A layout engine: something that can give every box and link of an ELK graph a place.
pub trait Placer {
    /// Places an ELK graph: the same graph back, with a position for every box and link.
    ///
    /// # Errors
    ///
    /// [`LayoutError`] when the engine fails.
    fn place(&self, graph: &Value) -> Result<Value, LayoutError>;
}

/// ELK as the `elk-layout` crate (elk-rs), in process: the same layout on every machine, and in
/// tests.
pub struct ElkRs;

impl Placer for ElkRs {
    fn place(&self, graph: &Value) -> Result<Value, LayoutError> {
        elk_layout::layout_value(graph.clone(), "{}").map_err(LayoutError)
    }
}

/// A rectangle on the picture: its top left corner and its size.
#[derive(Debug, Clone, Copy, PartialEq, Serialize)]
pub struct Frame {
    /// The left edge.
    pub x: f64,
    /// The top edge.
    pub y: f64,
    /// How wide it is.
    pub width: f64,
    /// How high it is.
    pub height: f64,
}

impl Frame {
    /// The middle of the rectangle.
    fn centre(&self) -> (f64, f64) {
        (self.x + self.width / 2.0, self.y + self.height / 2.0)
    }
}

/// A box with other shapes inside it, placed.
#[derive(Debug, Clone, Serialize)]
pub struct PlacedContainer {
    /// Where it is, and how large.
    pub frame: Frame,
    /// The name written on it.
    pub label: String,
    /// The small line above the label, when it has one.
    pub kind: Option<String>,
    /// Which colour of the theme: see [`Tone`](crate::draw::Tone).
    pub tone: usize,
    /// The id of what this stands for.
    pub element: String,
    /// Only a grouping (a package, a class of elements), not a thing in the model.
    pub grouping: bool,
    /// What became of it between two versions, and how much of that is drawn.
    pub mark: Option<Mark>,
}

/// A box with nothing drawn inside it but its own rows, placed.
#[derive(Debug, Clone, Serialize)]
pub struct PlacedBox {
    /// Where it is, and how large.
    pub frame: Frame,
    /// The name written on it.
    pub label: String,
    /// The small line above the label, when it has one.
    pub kind: Option<String>,
    /// Which colour of the theme: see [`Tone`](crate::draw::Tone).
    pub tone: usize,
    /// The id of what this stands for.
    pub element: String,
    /// The lines of its compartment, as they are written. Empty when rows are not drawn.
    pub rows: Vec<String>,
    /// How many boxes it stands for, when it is a container that was shut.
    pub holds: Option<usize>,
    /// What became of it between two versions, and how much of that is drawn.
    pub mark: Option<Mark>,
    /// Drawn pale: there, but not the point.
    pub faded: bool,
}

/// A link between two shapes, with its route.
#[derive(Debug, Clone, Serialize)]
pub struct PlacedLink {
    /// The points the line goes through, from its start to its arrowhead.
    pub points: Vec<(f64, f64)>,
    /// What the link says, which decides how it is drawn.
    pub kind: LinkKind,
    /// The id of the shape it leaves.
    pub from: String,
    /// The id of the shape it arrives at.
    pub to: String,
    /// What the link is called, whether or not that is written on it.
    pub name: Option<String>,
    /// The name as it is written on the link, when it is.
    pub label: Option<LinkLabel>,
    /// In a comparison: what became of it.
    pub mark: Option<Change>,
}

/// A link's name, where it is written.
#[derive(Debug, Clone, Serialize)]
pub struct LinkLabel {
    /// The left of the space the placer kept for it.
    pub x: f64,
    /// The top of that space.
    pub y: f64,
    /// The name, as it is written.
    pub text: String,
}

/// One thing in a placed scene.
#[derive(Debug, Clone, Serialize)]
#[serde(tag = "shape", rename_all = "lowercase")]
pub enum Shape {
    /// A box with other shapes inside it.
    Container(PlacedContainer),
    /// A box with nothing inside it but its own rows.
    Box(PlacedBox),
    /// A link between two shapes.
    Link(PlacedLink),
}

/// A view with a place for everything in it: what [`draw::svg`](crate::draw::svg) draws.
#[derive(Debug, Clone, Serialize)]
pub struct Placed {
    /// The view's title.
    pub title: String,
    /// How wide the whole picture is.
    pub width: f64,
    /// How high the whole picture is.
    pub height: f64,
    /// Containers first (outermost first), then links, then boxes: the order they are drawn in, so
    /// that what is in front is drawn last.
    pub shapes: Vec<Shape>,
}

fn number(value: &Value, key: &str) -> f64 {
    value.get(key).and_then(Value::as_f64).unwrap_or(0.0)
}

/// Every node's absolute box, by id. ELK gives a child's position inside its parent.
fn boxes(node: &Value, dx: f64, dy: f64, out: &mut HashMap<String, Frame>) {
    for child in node
        .get("children")
        .and_then(Value::as_array)
        .into_iter()
        .flatten()
    {
        let (x, y) = (dx + number(child, "x"), dy + number(child, "y"));
        if let Some(id) = child.get("id").and_then(Value::as_str) {
            out.insert(
                id.to_string(),
                Frame {
                    x,
                    y,
                    width: number(child, "width"),
                    height: number(child, "height"),
                },
            );
        }
        boxes(child, x, y, out);
    }
}

type Route = (Vec<(f64, f64)>, Option<(f64, f64)>);

/// Every edge's route and its label's place, by id, in absolute coordinates. An edge's points are
/// given inside its `container`.
fn routes(node: &Value, at: &HashMap<String, Frame>, out: &mut HashMap<String, Route>) {
    for edge in node
        .get("edges")
        .and_then(Value::as_array)
        .into_iter()
        .flatten()
    {
        let (dx, dy) = edge
            .get("container")
            .and_then(Value::as_str)
            .and_then(|id| at.get(id))
            .map(|b| (b.x, b.y))
            .unwrap_or((0.0, 0.0));
        let point = |p: &Value| (dx + number(p, "x"), dy + number(p, "y"));
        let mut points = Vec::new();
        for section in edge
            .get("sections")
            .and_then(Value::as_array)
            .into_iter()
            .flatten()
        {
            if let Some(start) = section.get("startPoint") {
                points.push(point(start));
            }
            for bend in section
                .get("bendPoints")
                .and_then(Value::as_array)
                .into_iter()
                .flatten()
            {
                points.push(point(bend));
            }
            if let Some(end) = section.get("endPoint") {
                points.push(point(end));
            }
        }
        let label = edge
            .get("labels")
            .and_then(Value::as_array)
            .and_then(|labels| labels.first())
            .filter(|label| label.get("x").is_some())
            .map(point);
        if let Some(id) = edge.get("id").and_then(Value::as_str) {
            out.insert(id.to_string(), (points, label));
        }
    }
    for child in node
        .get("children")
        .and_then(Value::as_array)
        .into_iter()
        .flatten()
    {
        routes(child, at, out);
    }
}

fn shapes(
    node: &Node,
    at: &HashMap<String, Frame>,
    options: &Options,
    containers: &mut Vec<Shape>,
    leaves: &mut Vec<Shape>,
) {
    let Some(frame) = at.get(&node.id) else {
        return;
    };
    if node.children.is_empty() {
        let rows = if options.rows && node.holds.is_none() {
            node.rows.iter().map(compose::row_text).collect()
        } else {
            Vec::new()
        };
        leaves.push(Shape::Box(PlacedBox {
            frame: *frame,
            label: node.label.clone(),
            kind: node.kind.clone(),
            tone: node.tone,
            element: node.id.clone(),
            rows,
            holds: node.holds,
            mark: node.mark,
            faded: node.faded,
        }));
    } else {
        containers.push(Shape::Container(PlacedContainer {
            frame: *frame,
            label: node.label.clone(),
            kind: node.kind.clone(),
            tone: node.tone,
            element: node.id.clone(),
            grouping: node.grouping,
            mark: node.mark,
        }));
        for child in &node.children {
            shapes(child, at, options, containers, leaves);
        }
    }
}

/// Where the line from a box's middle towards `to` leaves the box.
fn edge_of(b: &Frame, to: (f64, f64)) -> (f64, f64) {
    let (cx, cy) = b.centre();
    let (dx, dy) = (to.0 - cx, to.1 - cy);
    if dx == 0.0 && dy == 0.0 {
        return (cx, cy);
    }
    let across = if dx == 0.0 {
        f64::INFINITY
    } else {
        b.width / 2.0 / dx.abs()
    };
    let down = if dy == 0.0 {
        f64::INFINITY
    } else {
        b.height / 2.0 / dy.abs()
    };
    let t = across.min(down).min(1.0);
    (cx + dx * t, cy + dy * t)
}

/// The stress and force algorithms place by distance alone and take no account of a box's size, so
/// boxes can land on each other (ELK's own behaviour, the same in its Java and JavaScript forms).
/// This pushes the root's children apart until none overlap, keeps the padding, and resizes the
/// root. The root's own links are then straight lines that no longer fit, so their routes are
/// dropped and drawn afresh between the moved boxes.
fn spread(placed: &mut Value) {
    let algorithm = placed["layoutOptions"]["elk.algorithm"]
        .as_str()
        .unwrap_or("");
    if !(algorithm.ends_with(".stress") || algorithm.ends_with(".force")) {
        return;
    }
    let Some(children) = placed.get_mut("children").and_then(Value::as_array_mut) else {
        return;
    };
    let mut rects: Vec<Rect> = children.iter().map(Rect::of).collect();
    if !apart(&mut rects) {
        return;
    }
    let (width, height) = put(children, &rects);
    placed["width"] = width.into();
    placed["height"] = height.into();
    unroute(placed);
}

/// The room kept between two boxes that were pushed apart.
const SPREAD_GAP: f64 = 22.0;
/// The room kept around the boxes that were pushed apart.
const SPREAD_PAD: f64 = 20.0;

/// Where a box is and how large: its corner and its size along each axis, across then down.
#[derive(Clone, Copy)]
struct Rect {
    at: [f64; 2],
    size: [f64; 2],
}

impl Rect {
    /// Reads a placed box.
    fn of(placed: &Value) -> Rect {
        Rect {
            at: [number(placed, "x"), number(placed, "y")],
            size: [number(placed, "width"), number(placed, "height")],
        }
    }

    /// Returns the middle of the box along one axis.
    fn middle(&self, axis: usize) -> f64 {
        self.at[axis] + self.size[axis] / 2.0
    }

    /// Returns how far two boxes lie over each other along one axis, with the gap between them
    /// counted in: nothing or less when they are clear.
    fn over(&self, other: &Rect, axis: usize) -> f64 {
        let ends = (self.at[axis] + self.size[axis]).min(other.at[axis] + other.size[axis]);
        ends - self.at[axis].max(other.at[axis]) + SPREAD_GAP
    }
}

/// Pushes boxes apart until none lie over another, and returns whether any was moved. A crowd
/// that will not settle is opened out about its middle, and tried again.
fn apart(rects: &mut [Rect]) -> bool {
    const ROUNDS: usize = 40;
    const PUSHES: usize = 60;
    let mut moved = false;
    for round in 0..ROUNDS {
        for _ in 0..PUSHES {
            if !pushed(rects) {
                return moved;
            }
            moved = true;
        }
        if round + 1 < ROUNDS {
            for rect in rects.iter_mut() {
                for axis in [0, 1] {
                    rect.at[axis] = rect.middle(axis) * 1.2 - rect.size[axis] / 2.0;
                }
            }
        }
    }
    moved
}

/// Pushes each pair of boxes that lie over each other apart once, and returns whether any did.
/// They part along the way that needs the smaller move; the one further left (or up, or first)
/// goes back.
fn pushed(rects: &mut [Rect]) -> bool {
    let mut any = false;
    for i in 0..rects.len() {
        for j in i + 1..rects.len() {
            let over = [rects[i].over(&rects[j], 0), rects[i].over(&rects[j], 1)];
            if over[0] <= 0.01 || over[1] <= 0.01 {
                continue;
            }
            any = true;
            let axis = if over[0] < over[1] { 0 } else { 1 };
            let sign = if rects[i].middle(axis) <= rects[j].middle(axis) {
                1.0
            } else {
                -1.0
            };
            rects[i].at[axis] -= sign * over[axis] / 2.0;
            rects[j].at[axis] += sign * over[axis] / 2.0;
        }
    }
    any
}

/// Writes the boxes back where they now are, moved so that the padding is kept, and returns the
/// width and height that hold them.
fn put(children: &mut [Value], rects: &[Rect]) -> (f64, f64) {
    let least = |axis: usize| {
        rects
            .iter()
            .map(|rect| rect.at[axis])
            .fold(f64::INFINITY, f64::min)
    };
    let (left, top) = (least(0), least(1));
    let (mut width, mut height) = (0.0_f64, 0.0_f64);
    for (child, rect) in children.iter_mut().zip(rects) {
        let (x, y) = (
            rect.at[0] - left + SPREAD_PAD,
            rect.at[1] - top + SPREAD_PAD,
        );
        child["x"] = x.into();
        child["y"] = y.into();
        width = width.max(x + rect.size[0] + SPREAD_PAD);
        height = height.max(y + rect.size[1] + SPREAD_PAD);
    }
    (width, height)
}

/// Drops the routes of the root's own links, and where their names were put: the boxes have
/// moved, and the links are drawn afresh between them.
fn unroute(placed: &mut Value) {
    let root = placed["id"].as_str().unwrap_or("root").to_string();
    let edges = placed.get_mut("edges").and_then(Value::as_array_mut);
    for edge in edges.into_iter().flatten() {
        let container = edge.get("container").and_then(Value::as_str);
        if container.is_some_and(|container| container != root) {
            continue;
        }
        let Some(edge) = edge.as_object_mut() else {
            continue;
        };
        edge.remove("sections");
        let labels = edge.get_mut("labels").and_then(Value::as_array_mut);
        for label in labels.into_iter().flatten() {
            if let Some(label) = label.as_object_mut() {
                label.remove("x");
            }
        }
    }
}
/// Returns where a link runs and where its name goes: as the algorithm routed it, or, for a link
/// it did not route (stress and force route none; rectpacking and the like route none between
/// containers), a straight line from the edge of one box to the edge of the other, named halfway.
/// A link with an end that was not placed has no route.
fn routed(
    index: usize,
    link: &Link,
    lines: &HashMap<String, Route>,
    at: &HashMap<String, Frame>,
    options: &Options,
) -> Option<Route> {
    if let Some((points, label)) = lines.get(&format!("e{index}"))
        && points.len() >= 2
    {
        let mut points = points.clone();
        if compose::upside_down(options, link) {
            points.reverse();
        }
        return Some((points, *label));
    }
    let (a, b) = (at.get(&link.from)?, at.get(&link.to)?);
    let (start, end) = (edge_of(a, b.centre()), edge_of(b, a.centre()));
    let halfway = ((start.0 + end.0) / 2.0, (start.1 + end.1) / 2.0);
    Some((vec![start, end], Some(halfway)))
}

/// The placed scene: containers behind (outermost first), links between, boxes in front.
pub fn scene(placed: &Value, graph: &Graph, options: &Options) -> Placed {
    let mut placed = placed.clone();
    spread(&mut placed);
    let placed = &placed;
    let mut at = HashMap::new();
    boxes(placed, 0.0, 0.0, &mut at);
    let mut lines = HashMap::new();
    routes(placed, &at, &mut lines);

    let (mut out, mut leaves) = (Vec::new(), Vec::new());
    for node in &graph.nodes {
        shapes(node, &at, options, &mut out, &mut leaves);
    }
    for (index, link) in compose::drawn(graph, options).into_iter().enumerate() {
        let Some((points, label)) = routed(index, link, &lines, &at, options) else {
            continue;
        };
        let label = match (
            &link.label,
            label,
            options.labels && !compose::from_port(link, options),
        ) {
            (Some(text), Some((x, y)), true) => Some(LinkLabel {
                x,
                y,
                text: text.clone(),
            }),
            _ => None,
        };
        out.push(Shape::Link(PlacedLink {
            points,
            kind: link.kind,
            from: link.from.clone(),
            to: link.to.clone(),
            name: link.label.clone(),
            label,
            mark: link.mark,
        }));
    }
    out.extend(leaves);
    Placed {
        title: graph.title.clone(),
        width: number(placed, "width"),
        height: number(placed, "height"),
        shapes: out,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn boxes_placed_by_distance_are_pushed_apart() {
        let child = |id: &str, x: f64, y: f64| {
            json!({
                "id": id,
                "x": x,
                "y": y,
                "width": 100.0,
                "height": 40.0,
            })
        };
        let mut placed = json!({
            "id": "root", "width": 200.0, "height": 100.0,
            "layoutOptions": { "elk.algorithm": "org.eclipse.elk.stress" },
            "children": [child("a", 20.0, 20.0), child("b", 60.0, 30.0), child("c", 70.0, 25.0)],
            "edges": [{
                "id": "e0",
                "sources": ["a"],
                "targets": ["b"],
                "sections": [{
                    "startPoint": { "x": 70.0, "y": 40.0 },
                    "endPoint": { "x": 110.0, "y": 50.0 },
                }],
            }],
        });
        spread(&mut placed);
        let b: Vec<[f64; 4]> = placed["children"]
            .as_array()
            .unwrap()
            .iter()
            .map(|c| {
                [
                    number(c, "x"),
                    number(c, "y"),
                    number(c, "width"),
                    number(c, "height"),
                ]
            })
            .collect();
        for i in 0..b.len() {
            for j in i + 1..b.len() {
                let apart = b[i][0] + b[i][2] <= b[j][0]
                    || b[j][0] + b[j][2] <= b[i][0]
                    || b[i][1] + b[i][3] <= b[j][1]
                    || b[j][1] + b[j][3] <= b[i][1];
                assert!(apart, "{i} and {j} still overlap");
            }
            assert!(
                b[i][0] >= 20.0
                    && b[i][1] >= 20.0
                    && b[i][0] + b[i][2] <= number(&placed, "width")
                    && b[i][1] + b[i][3] <= number(&placed, "height")
            );
        }
        assert!(
            placed["edges"][0].get("sections").is_none(),
            "a route between moved boxes is drawn afresh"
        );
    }

    #[test]
    fn a_layered_placing_is_left_alone() {
        let mut placed = json!({
            "id": "root",
            "layoutOptions": { "elk.algorithm": "org.eclipse.elk.layered" },
            "children": [
                { "id": "a", "x": 0.0, "y": 0.0, "width": 50.0, "height": 50.0 },
                { "id": "b", "x": 10.0, "y": 10.0, "width": 50.0, "height": 50.0 },
            ],
        });
        let before = placed.clone();
        spread(&mut placed);
        assert_eq!(placed, before);
    }

    #[test]
    fn a_straight_link_leaves_from_the_edge_of_its_box() {
        let b = Frame {
            x: 0.0,
            y: 0.0,
            width: 100.0,
            height: 40.0,
        };
        assert_eq!(edge_of(&b, (300.0, 20.0)), (100.0, 20.0));
        assert_eq!(edge_of(&b, (50.0, -200.0)), (50.0, 0.0));
        assert_eq!(edge_of(&b, (50.0, 20.0)), (50.0, 20.0));
    }
}
