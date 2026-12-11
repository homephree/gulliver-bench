//! A placed scene as SVG.
//!
//! Positions are already fixed, and `look.rs` says how each shape appears, so this only writes
//! elements: one function a shape. They are built with the `svg` crate, which escapes every
//! attribute and every piece of text as it writes them, so nothing a model says can break the
//! picture.
//!
//! The page and the tests read these from a picture, so they are part of what it is:
//!
//! | Shape | Element | Classes | Says what it stands for with |
//! |---|---|---|---|
//! | Container | `g` | `container`, then `grouping` or `thing` | `data-element` |
//! | Box | `g` | `box` | `data-element`, and `data-tone` |
//! | Link | `g` | `link` | `data-from`, `data-to`, `data-name` |
//!
//! A shape that is marked has `added`, `removed` or `changed` as a further class. The first
//! element in a container's or a box's group is its rectangle.

mod look;

pub use look::Tone;

use crate::compose::{
    GROUP_TITLE, KIND_HEIGHT, KIND_SIZE, LABEL_SIZE, PAD, ROW_HEIGHT, ROW_SIZE, TITLE_HEIGHT,
    TITLE_SIZE,
};
use crate::place::{Frame, Placed, PlacedBox, PlacedContainer, PlacedLink, Shape};
use look::{Arrowhead, BoxLook, ContainerLook, LinkLook, Stroke};
use svg::node::element::path::Data;
use svg::node::element::{Definitions, Group, Line, Marker, Path, Rectangle, Text};
use svg::{Document, Node};

/// How far in from a container's left edge its kind and its label are written.
const CONTAINER_INSET: f64 = 14.0;
/// How far below a container's top the baseline of its kind is.
const CONTAINER_KIND_BASELINE: f64 = 15.0;
/// The same in a box, which is tighter.
const BOX_KIND_BASELINE: f64 = 14.0;
/// How far a label's baseline is above the bottom of the band it is written in.
const LABEL_RISE: f64 = 9.0;
/// The same for a row.
const ROW_RISE: f64 = 3.5;
/// How far right of the place the placer kept for it a link's name starts.
const LINK_NAME_INSET: f64 = 3.0;

/// Draws a placed scene as an SVG document.
///
/// Shapes are drawn in the scene's order, so what it lists last is in front. The picture is at
/// least one unit each way, so that an empty scene is still a picture.
pub fn svg(placed: &Placed) -> String {
    let (width, height) = (placed.width.ceil().max(1.0), placed.height.ceil().max(1.0));
    let mut picture = Document::new()
        .set("viewBox", (0, 0, width, height))
        .set("width", width)
        .set("height", height)
        .set("font-family", look::FONT)
        .add(arrowheads())
        .add(background());
    for shape in &placed.shapes {
        picture.append(match shape {
            Shape::Container(container) => draw_container(container),
            Shape::Link(link) => draw_link(link),
            Shape::Box(leaf) => draw_box(leaf),
        });
    }
    format!("{picture}\n")
}

/// The white page behind the picture.
fn background() -> Rectangle {
    Rectangle::new()
        .set("width", "100%")
        .set("height", "100%")
        .set("fill", look::WHITE)
}

/// The two heads a link can end in, defined once for every link to refer to.
fn arrowheads() -> Definitions {
    let arrow = Path::new()
        .set("d", triangle(0, 10))
        .set("fill", look::LINK_GREY);
    let parent = Path::new()
        .set("d", triangle(1, 11))
        .set("fill", look::WHITE)
        .set("stroke", look::LINK_GREY);
    Definitions::new()
        .add(arrowhead(Arrowhead::Arrow, 10, 7, arrow))
        .add(arrowhead(Arrowhead::Parent, 12, 10, parent))
}

/// A triangle pointing right, from `near` to `far` both across and down.
fn triangle(near: i32, far: i32) -> Data {
    Data::new()
        .move_to((near, near))
        .line_to((far, (near + far) / 2))
        .line_to((near, far))
        .close()
}

/// A link's head: `shape`, drawn in a square `size` on a side and shown `shown` wide, with its
/// point where the link ends and turned the way the link arrives.
fn arrowhead(head: Arrowhead, size: i32, shown: i32, shape: Path) -> Marker {
    Marker::new()
        .set("id", head.id())
        .set("viewBox", (0, 0, size, size))
        .set("refX", size - 1)
        .set("refY", size / 2)
        .set("markerWidth", shown)
        .set("markerHeight", shown)
        .set("orient", "auto-start-reverse")
        .add(shape)
}

/// A container: a filled rectangle behind what it holds, with its kind and its label at its top
/// left.
fn draw_container(container: &PlacedContainer) -> Group {
    let look = ContainerLook::of(container);
    let Frame { x, y, .. } = container.frame;
    let left = x + CONTAINER_INSET;
    let mut group = Group::new()
        .set("class", look.classes)
        .set("data-element", container.element.as_str())
        .add(
            rectangle(container.frame, look::CONTAINER_CORNER)
                .set("fill", look.fill)
                .set("fill-opacity", look::CONTAINER_FILL_OPACITY)
                .set("stroke", look.line)
                .set("stroke-opacity", look.line_opacity),
        );
    let mut top = y;
    if let Some(kind) = &container.kind {
        let baseline = y + CONTAINER_KIND_BASELINE;
        group.append(kind_line(kind, left, baseline, look.line));
        top += KIND_HEIGHT;
    }
    let baseline = top + GROUP_TITLE - LABEL_RISE;
    group.append(label(&container.label, left, baseline, look.line));
    group
}

/// A box: a rectangle with its kind and its label, and under them either its rows below a rule or,
/// for a container that was shut, how many it holds.
fn draw_box(leaf: &PlacedBox) -> Group {
    let look = BoxLook::of(leaf);
    let Frame { x, y, .. } = leaf.frame;
    let left = x + PAD;
    let body = rectangle(leaf.frame, look::BOX_CORNER).set("fill", look.fill);
    let mut group = Group::new()
        .set("class", look.classes)
        .set("data-tone", leaf.tone)
        .set("data-element", leaf.element.as_str())
        .add(stroked(body, &look.outline));
    let mut top = y;
    if let Some(kind) = &leaf.kind {
        let baseline = y + BOX_KIND_BASELINE;
        group.append(kind_line(kind, left, baseline, look.outline.colour));
        top += KIND_HEIGHT;
    }
    let baseline = top + TITLE_HEIGHT - LABEL_RISE;
    group.append(label(&leaf.label, left, baseline, look.ink));

    let compartment = top + TITLE_HEIGHT;
    let row = |index: usize, words: &str| {
        let baseline = compartment + (index + 1) as f64 * ROW_HEIGHT - ROW_RISE;
        text(words, left, baseline, ROW_SIZE, look.soft_ink)
    };
    if let Some(count) = leaf.holds {
        group.append(row(0, &format!("{count} inside")));
    } else if !leaf.rows.is_empty() {
        group.append(rule(leaf.frame, compartment, look.outline.colour));
        for (index, words) in leaf.rows.iter().enumerate() {
            group.append(row(index, words));
        }
    }
    group
}

/// A link: a line through its points that ends in an arrowhead, with its name beside it when the
/// scene says where.
fn draw_link(link: &PlacedLink) -> Group {
    let look = LinkLook::of(link);
    let line = Path::new()
        .set("d", route(&link.points))
        .set("fill", "none")
        .set("marker-end", format!("url(#{})", look.head.id()));
    let mut group = Group::new()
        .set("class", look.classes)
        .set("data-from", link.from.as_str())
        .set("data-to", link.to.as_str())
        .set("data-name", link.name.as_deref().unwrap_or_default())
        .add(stroked(line, &look.stroke));
    if let Some(name) = &link.label {
        // The placer says where the top left of the name is; writing stands on a baseline, which
        // is the height of the letters further down.
        let (left, baseline) = (name.x + LINK_NAME_INSET, name.y + LABEL_SIZE);
        group.append(
            text(&name.text, left, baseline, LABEL_SIZE, look.stroke.colour)
                .set("paint-order", "stroke")
                .set("stroke", look::WHITE)
                .set("stroke-width", look::HALO_WIDTH),
        );
    }
    group
}

/// The line through a link's points, as the data of a path.
fn route(points: &[(f64, f64)]) -> Data {
    let Some((start, rest)) = points.split_first() else {
        return Data::new();
    };
    rest.iter()
        .fold(Data::new().move_to(*start), |line, point| {
            line.line_to(*point)
        })
}

/// A rectangle where a frame says, with rounded corners; still to be filled and outlined.
fn rectangle(frame: Frame, corner: f64) -> Rectangle {
    Rectangle::new()
        .set("x", frame.x)
        .set("y", frame.y)
        .set("width", frame.width)
        .set("height", frame.height)
        .set("rx", corner)
}

/// The line across a box between its label and its rows.
fn rule(frame: Frame, y: f64, colour: &str) -> Line {
    Line::new()
        .set("x1", frame.x)
        .set("y1", y)
        .set("x2", frame.x + frame.width)
        .set("y2", y)
        .set("stroke", colour)
        .set("stroke-opacity", look::RULE_OPACITY)
}

/// Gives a shape its line: the colour, the width, and the dashes if there are any.
fn stroked<T: Node>(mut shape: T, stroke: &Stroke) -> T {
    shape.assign("stroke", stroke.colour);
    shape.assign("stroke-width", stroke.width);
    if let Some(dashes) = stroke.dashes {
        shape.assign("stroke-dasharray", dashes);
    }
    shape
}

/// One line of writing, which starts at `left` and stands on `baseline`.
fn text(words: &str, left: f64, baseline: f64, size: f64, colour: &str) -> Text {
    Text::new(words)
        .set("x", left)
        .set("y", baseline)
        .set("font-size", size)
        .set("fill", colour)
}

/// A shape's label: its name, in bold.
fn label(name: &str, left: f64, baseline: f64, colour: &str) -> Text {
    text(name, left, baseline, TITLE_SIZE, colour).set("font-weight", 600)
}

/// The small line above a label that says what kind of thing this is, in guillemets.
fn kind_line(kind: &str, left: f64, baseline: f64, colour: &str) -> Text {
    text(&format!("«{kind}»"), left, baseline, KIND_SIZE, colour)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::data::{Change, LinkKind, Mark};
    use crate::place::LinkLabel;
    use roxmltree::{Document as Parsed, Node as Element};

    const SERVICE: &str = "https://example.test/clinic#day-surgery";

    fn scene(shapes: Vec<Shape>) -> Placed {
        Placed {
            title: "A test".into(),
            width: 399.2,
            height: 300.0,
            shapes,
        }
    }

    fn a_box() -> PlacedBox {
        PlacedBox {
            frame: Frame {
                x: 20.0,
                y: 30.0,
                width: 160.0,
                height: 76.0,
            },
            label: "Day surgery".into(),
            kind: Some("Service".into()),
            tone: 3,
            element: SERVICE.into(),
            rows: vec!["hours: 8 to 6".into(), "sites: 2 *".into()],
            holds: None,
            mark: None,
            faded: false,
        }
    }

    fn a_container() -> PlacedContainer {
        PlacedContainer {
            frame: Frame {
                x: 0.0,
                y: 0.0,
                width: 300.0,
                height: 200.0,
            },
            label: "Operations".into(),
            kind: None,
            tone: 3,
            element: "package::Operations".into(),
            grouping: true,
            mark: None,
        }
    }

    fn a_link() -> PlacedLink {
        PlacedLink {
            points: vec![(10.0, 20.0), (60.5, 20.0), (60.5, 80.0)],
            kind: LinkKind::Relationship,
            from: "staff-gps".into(),
            to: SERVICE.into(),
            name: Some("works in".into()),
            label: None,
            mark: None,
        }
    }

    /// The groups in a picture, in the order they were drawn.
    fn groups<'a>(picture: &'a Parsed) -> Vec<Element<'a, 'a>> {
        picture
            .root_element()
            .children()
            .filter(|child| child.has_tag_name("g"))
            .collect()
    }

    /// What is written in a group, a line of writing at a time.
    fn written<'a>(group: Element<'a, 'a>) -> Vec<&'a str> {
        group
            .children()
            .filter(|child| child.has_tag_name("text"))
            .map(|line| line.text().unwrap_or_default().trim())
            .collect()
    }

    fn only_child<'a>(group: Element<'a, 'a>, name: &str) -> Element<'a, 'a> {
        let mut found = group.children().filter(|child| child.has_tag_name(name));
        let child = found.next().unwrap_or_else(|| panic!("no {name}"));
        assert!(found.next().is_none(), "more than one {name}");
        child
    }

    #[test]
    fn a_picture_is_an_svg_document_the_size_of_its_scene() {
        let text = svg(&scene(Vec::new()));
        let picture = Parsed::parse(&text).unwrap();
        let root = picture.root_element();
        assert!(root.has_tag_name(("http://www.w3.org/2000/svg", "svg")));
        assert_eq!(root.attribute("viewBox"), Some("0 0 400 300"));
        assert_eq!(
            (root.attribute("width"), root.attribute("height")),
            (Some("400"), Some("300"))
        );
        assert!(text.starts_with("<svg ") && text.ends_with("</svg>\n"));
    }

    #[test]
    fn an_empty_scene_is_still_a_picture() {
        let nothing = Placed {
            title: String::new(),
            width: 0.0,
            height: 0.0,
            shapes: Vec::new(),
        };
        let text = svg(&nothing);
        let picture = Parsed::parse(&text).unwrap();
        assert_eq!(picture.root_element().attribute("viewBox"), Some("0 0 1 1"));
    }

    #[test]
    fn both_arrowheads_are_defined_for_links_to_refer_to() {
        let text = svg(&scene(Vec::new()));
        let picture = Parsed::parse(&text).unwrap();
        let ids: Vec<_> = picture
            .descendants()
            .filter(|node| node.has_tag_name("marker"))
            .filter_map(|marker| marker.attribute("id"))
            .collect();
        assert_eq!(ids, [Arrowhead::Arrow.id(), Arrowhead::Parent.id()]);
    }

    #[test]
    fn shapes_are_drawn_in_the_scenes_order() {
        let text = svg(&scene(vec![
            Shape::Container(a_container()),
            Shape::Link(a_link()),
            Shape::Box(a_box()),
        ]));
        let picture = Parsed::parse(&text).unwrap();
        let classes: Vec<_> = groups(&picture)
            .iter()
            .filter_map(|group| group.attribute("class"))
            .collect();
        assert_eq!(classes, ["container grouping", "link", "box"]);
    }

    #[test]
    fn a_box_says_what_it_stands_for_and_where_it_is() {
        let text = svg(&scene(vec![Shape::Box(a_box())]));
        let picture = Parsed::parse(&text).unwrap();
        let group = groups(&picture)[0];
        assert_eq!(group.attribute("data-element"), Some(SERVICE));
        assert_eq!(group.attribute("data-tone"), Some("3"));

        let rectangle = group.first_element_child().unwrap();
        assert!(rectangle.has_tag_name("rect"));
        let at = ["x", "y", "width", "height"].map(|name| rectangle.attribute(name).unwrap());
        assert_eq!(at, ["20", "30", "160", "76"]);
    }

    #[test]
    fn a_box_is_written_as_its_kind_its_label_and_its_rows_under_a_rule() {
        let text = svg(&scene(vec![Shape::Box(a_box())]));
        let picture = Parsed::parse(&text).unwrap();
        let group = groups(&picture)[0];
        assert_eq!(
            written(group),
            ["«Service»", "Day surgery", "hours: 8 to 6", "sites: 2 *"]
        );
        // The kind's band, then the label's: the rule is where the rows begin.
        let rule = only_child(group, "line");
        let below = (30.0 + KIND_HEIGHT + TITLE_HEIGHT).to_string();
        assert_eq!(rule.attribute("y1"), Some(below.as_str()));
        assert_eq!(
            (rule.attribute("x1"), rule.attribute("x2")),
            (Some("20"), Some("180"))
        );
    }

    #[test]
    fn a_box_with_no_rows_has_no_rule() {
        let plain = PlacedBox {
            rows: Vec::new(),
            kind: None,
            ..a_box()
        };
        let text = svg(&scene(vec![Shape::Box(plain)]));
        let picture = Parsed::parse(&text).unwrap();
        let group = groups(&picture)[0];
        assert_eq!(written(group), ["Day surgery"]);
        assert!(!group.children().any(|child| child.has_tag_name("line")));
    }

    #[test]
    fn a_shut_box_says_how_many_it_holds_and_not_its_rows() {
        let shut = PlacedBox {
            holds: Some(9),
            ..a_box()
        };
        let text = svg(&scene(vec![Shape::Box(shut)]));
        let picture = Parsed::parse(&text).unwrap();
        let group = groups(&picture)[0];
        assert_eq!(written(group), ["«Service»", "Day surgery", "9 inside"]);
        assert!(!group.children().any(|child| child.has_tag_name("line")));
    }

    #[test]
    fn a_container_is_a_grouping_or_a_thing_with_its_label_at_the_top() {
        let thing = PlacedContainer {
            grouping: false,
            kind: Some("Site".into()),
            ..a_container()
        };
        let text = svg(&scene(vec![
            Shape::Container(a_container()),
            Shape::Container(thing),
        ]));
        let picture = Parsed::parse(&text).unwrap();
        let groups = groups(&picture);
        assert_eq!(groups[0].attribute("class"), Some("container grouping"));
        assert_eq!(
            groups[0].attribute("data-element"),
            Some("package::Operations")
        );
        assert_eq!(written(groups[0]), ["Operations"]);
        assert_eq!(groups[1].attribute("class"), Some("container thing"));
        assert_eq!(written(groups[1]), ["«Site»", "Operations"]);
        assert!(
            groups[1]
                .first_element_child()
                .unwrap()
                .has_tag_name("rect")
        );
    }

    #[test]
    fn a_link_says_both_its_ends_and_its_name_and_goes_through_its_points() {
        let text = svg(&scene(vec![Shape::Link(a_link())]));
        let picture = Parsed::parse(&text).unwrap();
        let group = groups(&picture)[0];
        assert_eq!(group.attribute("data-from"), Some("staff-gps"));
        assert_eq!(group.attribute("data-to"), Some(SERVICE));
        assert_eq!(group.attribute("data-name"), Some("works in"));

        let line = only_child(group, "path");
        assert_eq!(line.attribute("d"), Some("M10,20 L60.5,20 L60.5,80"));
        assert_eq!(line.attribute("marker-end"), Some("url(#arrow)"));
        assert_eq!(line.attribute("fill"), Some("none"));
        assert!(
            written(group).is_empty(),
            "its name is written only where the scene says"
        );
    }

    #[test]
    fn a_links_name_is_written_where_the_scene_says() {
        let named = PlacedLink {
            label: Some(LinkLabel {
                x: 30.0,
                y: 40.0,
                text: "works in".into(),
            }),
            ..a_link()
        };
        let text = svg(&scene(vec![Shape::Link(named)]));
        let picture = Parsed::parse(&text).unwrap();
        let group = groups(&picture)[0];
        assert_eq!(written(group), ["works in"]);
        let name = only_child(group, "text");
        assert_eq!(
            (name.attribute("x"), name.attribute("y")),
            (Some("33"), Some("50"))
        );
    }

    #[test]
    fn a_link_with_no_name_says_so_and_extends_ends_in_a_hollow_triangle() {
        let nameless = PlacedLink {
            name: None,
            kind: LinkKind::Extends,
            ..a_link()
        };
        let text = svg(&scene(vec![Shape::Link(nameless)]));
        let picture = Parsed::parse(&text).unwrap();
        let group = groups(&picture)[0];
        assert_eq!(group.attribute("data-name"), Some(""));
        let line = only_child(group, "path");
        assert_eq!(line.attribute("marker-end"), Some("url(#parent)"));
        assert_eq!(line.attribute("stroke-dasharray"), Some("5 3"));
    }

    #[test]
    fn a_mark_is_a_class_and_a_heavier_line() {
        let added = PlacedBox {
            mark: Some(Mark::Full(Change::Added)),
            ..a_box()
        };
        let text = svg(&scene(vec![Shape::Box(added)]));
        let picture = Parsed::parse(&text).unwrap();
        let group = groups(&picture)[0];
        assert_eq!(group.attribute("class"), Some("box added"));
        let rectangle = group.first_element_child().unwrap();
        assert_eq!(rectangle.attribute("stroke-width"), Some("2"));
    }

    #[test]
    fn nothing_a_model_says_can_break_the_picture() {
        const AWKWARD: &str = r#"Tom & "Jerry" <b>it's</b> ]]> &amp;"#;
        let leaf = PlacedBox {
            label: AWKWARD.into(),
            kind: Some(AWKWARD.into()),
            element: AWKWARD.into(),
            rows: vec![AWKWARD.into()],
            ..a_box()
        };
        let container = PlacedContainer {
            label: AWKWARD.into(),
            element: AWKWARD.into(),
            ..a_container()
        };
        let link = PlacedLink {
            from: AWKWARD.into(),
            to: AWKWARD.into(),
            name: Some(AWKWARD.into()),
            label: Some(LinkLabel {
                x: 0.0,
                y: 0.0,
                text: AWKWARD.into(),
            }),
            ..a_link()
        };
        let text = svg(&scene(vec![
            Shape::Container(container),
            Shape::Link(link),
            Shape::Box(leaf),
        ]));
        let picture = Parsed::parse(&text).expect("the picture is well-formed");
        let groups = groups(&picture);
        assert_eq!(groups.len(), 3, "nothing written was taken for an element");

        assert_eq!(groups[0].attribute("data-element"), Some(AWKWARD));
        assert_eq!(written(groups[0]), [AWKWARD]);
        for name in ["data-from", "data-to", "data-name"] {
            assert_eq!(groups[1].attribute(name), Some(AWKWARD));
        }
        assert_eq!(written(groups[1]), [AWKWARD]);
        assert_eq!(groups[2].attribute("data-element"), Some(AWKWARD));
        let kind = format!("«{AWKWARD}»");
        assert_eq!(written(groups[2]), [kind.as_str(), AWKWARD, AWKWARD]);
    }
}
