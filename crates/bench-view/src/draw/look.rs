//! How each shape looks: its colours, its lines, and the words the page's styles know it by.
//!
//! All of it is decided here, from what the shape is, before anything is written. The
//! [writer](super) asks for a shape's look and writes what it is told, so no rule about appearance
//! is in among the elements, and every rule can be tested as plain data.

use crate::data::{Change, LinkKind, Mark};
use crate::place::{PlacedBox, PlacedContainer, PlacedLink};

/// The page behind everything, the inside of a plain box, and the halo round a link's name.
pub const WHITE: &str = "#ffffff";
/// A link that is not marked, and both arrowheads.
pub const LINK_GREY: &str = "#55606e";

const INK: &str = "#1d2430";
const SOFT_INK: &str = "#3a4350";
const FADED_INK: &str = "#9aa3ae";
const FADED_SOFT_INK: &str = "#aab1ba";
const FADED_FILL: &str = "#f6f7f9";
const FADED_LINE: &str = "#b6bcc5";

/// The writing in every picture, where the reader's machine has it.
pub const FONT: &str = "Inter, -apple-system, Helvetica, Arial, sans-serif";

/// How round the corners of a container are.
pub const CONTAINER_CORNER: f64 = 8.0;
/// How round the corners of a box are.
pub const BOX_CORNER: f64 = 4.0;
/// How much of a container's fill covers what is behind it.
pub const CONTAINER_FILL_OPACITY: f64 = 0.75;
/// The line between a box's label and its rows: the outline's colour, fainter.
pub const RULE_OPACITY: f64 = 0.4;
/// The white round the letters of a link's name, so that it reads where it crosses a line.
pub const HALO_WIDTH: f64 = 3.0;
/// The outline of a container that is only a grouping: there, and out of the way.
const QUIET_OUTLINE: f64 = 0.35;
/// The outline of a container that is a thing, or is marked.
const STRONG_OUTLINE: f64 = 0.9;

/// The width of a box's outline, of a link, and of either when it is marked.
const OUTLINE_WIDTH: f64 = 1.0;
const LINK_WIDTH: f64 = 1.1;
const MARKED_WIDTH: f64 = 2.0;

/// Dashes and gaps, as SVG's `stroke-dasharray` takes them.
const SHUT_DASHES: &str = "4 2";
const FADED_DASHES: &str = "2 3";
const REMOVED_BOX_DASHES: &str = "3 3";
const REMOVED_LINK_DASHES: &str = "2 4";
const SIGNED_CHANGE_DASHES: &str = "7 3";
const EXTENDS_DASHES: &str = "5 3";

/// One colour of the theme: a soft fill and the strong line that goes with it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Tone {
    /// The colour inside a box, as CSS writes it.
    pub fill: &'static str,
    /// The colour of a box's edge, as CSS writes it.
    pub line: &'static str,
}

const TONES: [Tone; 10] = [
    Tone::new("#eef4fb", "#3b6ea5"),
    Tone::new("#f1f7ee", "#4f8a3c"),
    Tone::new("#fbf3ea", "#b06a1f"),
    Tone::new("#f6eff9", "#7d4a9c"),
    Tone::new("#fbeeee", "#b04545"),
    Tone::new("#ecf7f6", "#2f8580"),
    Tone::new("#f7f6ea", "#8a7f24"),
    Tone::new("#f0f0f4", "#5a5f78"),
    Tone::new("#fdf0f6", "#a8447a"),
    Tone::new("#eef6f1", "#3c7d5c"),
];

impl Tone {
    const fn new(fill: &'static str, line: &'static str) -> Tone {
        Tone { fill, line }
    }

    /// The theme's colour for a number. There are ten, used in turn: the eleventh is the first
    /// again.
    pub fn of(number: usize) -> Tone {
        TONES[number % TONES.len()]
    }
}

/// A drawn line: its colour, how wide it is, and its dashes if it has any.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Stroke {
    /// The line's colour, as CSS writes it.
    pub colour: &'static str,
    /// How wide the line is, in the picture's units.
    pub width: f64,
    /// The lengths of dash and gap, as SVG's `stroke-dasharray` takes them. `None` is a solid line.
    pub dashes: Option<&'static str>,
}

impl Stroke {
    const fn solid(colour: &'static str, width: f64) -> Stroke {
        Stroke {
            colour,
            width,
            dashes: None,
        }
    }

    /// The same line, broken into dashes.
    const fn dashed(self, dashes: &'static str) -> Stroke {
        Stroke {
            dashes: Some(dashes),
            ..self
        }
    }
}

/// How a mark is shown, on whatever shape carries it.
struct Marking {
    /// The word added to the shape's classes.
    word: &'static str,
    /// The colour of the shape's outline, or of a link itself.
    line: &'static str,
    /// The fill of a box.
    wash: &'static str,
}

impl Marking {
    fn of(mark: Change) -> Marking {
        let (word, line, wash) = match mark {
            Change::Added => ("added", "#2e8b3d", "#e9f7ec"),
            Change::Removed => ("removed", "#c03a3a", "#fbeaea"),
            Change::Changed => ("changed", "#c98a0c", "#fdf5e1"),
        };
        Marking { word, line, wash }
    }
}

impl Tone {
    /// Returns the colours a mark is drawn in: the wash of a marked box and its line. A key that
    /// says what the marks of a comparison mean is made of these.
    pub fn marked(mark: Change) -> Tone {
        let Marking { line, wash, .. } = Marking::of(mark);
        Tone { fill: wash, line }
    }
}

/// A shape's classes: what it is, then the word for what became of it when it is marked. One
/// that carries only a sign says `signed` before that word.
fn classes(what: &[&'static str], mark: Option<Mark>) -> Vec<&'static str> {
    let signed = matches!(mark, Some(Mark::Sign(_))).then_some("signed");
    let word = mark.map(|mark| Marking::of(mark.change()).word);
    what.iter().copied().chain(signed).chain(word).collect()
}

/// A link's classes: that it is a link, then the word for what became of it when it is marked.
fn link_classes(mark: Option<Change>) -> Vec<&'static str> {
    classes(&["link"], mark.map(Mark::Full))
}

/// How a box is drawn.
#[derive(Debug, Clone, PartialEq)]
pub struct BoxLook {
    /// The classes its element carries, which the page and the tests read: that it is a box, and
    /// the word for what became of it when it is marked.
    pub classes: Vec<&'static str>,
    /// The colour inside it.
    pub fill: &'static str,
    /// The line round it.
    pub outline: Stroke,
    /// The colour of the label.
    pub ink: &'static str,
    /// The colour of what is written under the label: the rows, or how many a shut box holds.
    pub soft_ink: &'static str,
}

impl BoxLook {
    /// Decides a box's look. A mark in full comes first, then fading, then whether the box is a
    /// container that was shut; a plain box is white with an outline in its tone. A sign changes
    /// the outline of whichever of those it is, and nothing else.
    pub fn of(shape: &PlacedBox) -> BoxLook {
        let tone = Tone::of(shape.tone);
        let lid = Lid::of(shape);
        let plain = Stroke::solid(tone.line, OUTLINE_WIDTH);
        let (fill, outline) = match shape.mark {
            Some(Mark::Full(change)) => (Marking::of(change).wash, marked_outline(change, lid)),
            _ if shape.faded => (FADED_FILL, faded_outline()),
            _ if lid == Lid::Shut => (tone.fill, plain.dashed(SHUT_DASHES)),
            _ => (WHITE, plain),
        };
        let outline = match shape.mark {
            Some(Mark::Sign(change)) => signed_outline(change),
            _ => outline,
        };
        let (ink, soft_ink) = if shape.faded {
            (FADED_INK, FADED_SOFT_INK)
        } else {
            (INK, SOFT_INK)
        };
        BoxLook {
            classes: classes(&["box"], shape.mark),
            fill,
            outline,
            ink,
            soft_ink,
        }
    }
}

/// The outline of a marked box: heavier, and in its mark's colour. One that was removed is dotted;
/// a shut container that was added or changed stays dashed, as a shut container is.
fn marked_outline(mark: Change, lid: Lid) -> Stroke {
    let outline = Stroke::solid(Marking::of(mark).line, MARKED_WIDTH);
    match (mark, lid) {
        (Change::Removed, _) => outline.dashed(REMOVED_BOX_DASHES),
        (Change::Added | Change::Changed, Lid::Shut) => outline.dashed(SHUT_DASHES),
        (Change::Added | Change::Changed, Lid::Open) => outline,
    }
}

/// Whether a box is a container drawn shut, standing for what it holds, or a box like any other.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Lid {
    Open,
    Shut,
}

impl Lid {
    fn of(shape: &PlacedBox) -> Lid {
        match shape.holds {
            Some(_) => Lid::Shut,
            None => Lid::Open,
        }
    }
}

/// The outline of a box that carries a sign: heavier, and in the colour of what became of it. One
/// that changed is dashed, so that it is told from one that was added without its colour.
fn signed_outline(change: Change) -> Stroke {
    let outline = Stroke::solid(Marking::of(change).line, MARKED_WIDTH);
    match change {
        Change::Changed => outline.dashed(SIGNED_CHANGE_DASHES),
        Change::Added | Change::Removed => outline,
    }
}

/// The outline of a box that is drawn pale.
fn faded_outline() -> Stroke {
    Stroke::solid(FADED_LINE, OUTLINE_WIDTH).dashed(FADED_DASHES)
}

/// How a container is drawn.
#[derive(Debug, Clone, PartialEq)]
pub struct ContainerLook {
    /// The classes its element carries: that it is a container, and the word for what became of
    /// it when it is marked.
    pub classes: Vec<&'static str>,
    /// The colour inside it.
    pub fill: &'static str,
    /// The colour of the outline and of the writing.
    pub line: &'static str,
    /// How much of the outline covers what is behind it: a grouping's is quiet.
    pub line_opacity: f64,
}

impl ContainerLook {
    /// Decides a container's look: filled in its tone, and outlined in it unless it is marked. A
    /// grouping's outline is quiet, so that the things in it are what is seen.
    pub fn of(shape: &PlacedContainer) -> ContainerLook {
        let tone = Tone::of(shape.tone);
        let role = if shape.grouping { "grouping" } else { "thing" };
        let quiet = shape.grouping && shape.mark.is_none();
        ContainerLook {
            classes: classes(&["container", role], shape.mark),
            fill: tone.fill,
            line: shape
                .mark
                .map_or(tone.line, |mark| Marking::of(mark.change()).line),
            line_opacity: if quiet { QUIET_OUTLINE } else { STRONG_OUTLINE },
        }
    }
}

/// What a link ends in.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Arrowhead {
    /// A filled arrow: a reference or a relationship.
    Arrow,
    /// A hollow triangle: one class is a kind of another.
    Parent,
}

impl Arrowhead {
    /// The id its marker has in the picture.
    pub fn id(self) -> &'static str {
        match self {
            Arrowhead::Arrow => "arrow",
            Arrowhead::Parent => "parent",
        }
    }
}

/// How a link is drawn.
#[derive(Debug, Clone, PartialEq)]
pub struct LinkLook {
    /// The classes its element carries: that it is a link, and the word for what became of it
    /// when it is marked.
    pub classes: Vec<&'static str>,
    /// The line itself.
    pub stroke: Stroke,
    /// What the line ends in.
    pub head: Arrowhead,
}

impl LinkLook {
    /// Decides a link's look: grey and thin, or in its mark's colour and heavier. `extends` is
    /// dashed and ends in a hollow triangle; a link that was removed is dotted, whatever it says.
    pub fn of(shape: &PlacedLink) -> LinkLook {
        let line = match shape.mark {
            Some(mark) => Stroke::solid(Marking::of(mark).line, MARKED_WIDTH),
            None => Stroke::solid(LINK_GREY, LINK_WIDTH),
        };
        let (head, line) = match shape.kind {
            LinkKind::Extends => (Arrowhead::Parent, line.dashed(EXTENDS_DASHES)),
            LinkKind::Reference | LinkKind::Relationship => (Arrowhead::Arrow, line),
        };
        let removed = shape.mark == Some(Change::Removed);
        LinkLook {
            classes: link_classes(shape.mark),
            stroke: if removed {
                line.dashed(REMOVED_LINK_DASHES)
            } else {
                line
            },
            head,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::place::Frame;

    /// The tone the shapes below are given.
    const TONE: Tone = TONES[1];

    fn a_box() -> PlacedBox {
        PlacedBox {
            frame: Frame {
                x: 0.0,
                y: 0.0,
                width: 120.0,
                height: 40.0,
            },
            label: "Day surgery".into(),
            kind: None,
            tone: 1,
            element: "svc-day-surgery".into(),
            rows: Vec::new(),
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
            tone: 1,
            element: "package::Operations".into(),
            grouping: true,
            mark: None,
        }
    }

    fn a_link(kind: LinkKind, mark: Option<Change>) -> PlacedLink {
        PlacedLink {
            points: vec![(0.0, 0.0), (10.0, 0.0)],
            kind,
            from: "a".into(),
            to: "b".into(),
            name: None,
            label: None,
            mark,
        }
    }

    /// The look of a box that is marked, and shut round `holds` others if that is given.
    fn marked_box(mark: Change, holds: Option<usize>) -> BoxLook {
        let mark = Some(Mark::Full(mark));
        BoxLook::of(&PlacedBox {
            mark,
            holds,
            ..a_box()
        })
    }

    #[test]
    fn the_tones_are_used_in_turn() {
        assert_eq!(Tone::of(1), TONE);
        assert_eq!(Tone::of(TONES.len() + 1), TONE);
    }

    #[test]
    fn a_plain_box_is_white_with_a_solid_outline_in_its_tone() {
        let look = BoxLook::of(&a_box());
        assert_eq!(look.classes, ["box"]);
        assert_eq!(look.fill, WHITE);
        assert_eq!(look.outline, Stroke::solid(TONE.line, OUTLINE_WIDTH));
        assert_eq!((look.ink, look.soft_ink), (INK, SOFT_INK));
    }

    #[test]
    fn a_shut_container_is_a_box_filled_with_its_tone_and_dashed() {
        let holds = Some(9);
        let look = BoxLook::of(&PlacedBox { holds, ..a_box() });
        let dashed = Stroke::solid(TONE.line, OUTLINE_WIDTH).dashed(SHUT_DASHES);
        assert_eq!((look.fill, look.outline), (TONE.fill, dashed));
    }

    #[test]
    fn a_marked_box_is_washed_and_outlined_heavily_in_its_marks_colour() {
        let marks = [
            (Change::Added, "added"),
            (Change::Removed, "removed"),
            (Change::Changed, "changed"),
        ];
        for (mark, word) in marks {
            let (look, marking) = (marked_box(mark, None), Marking::of(mark));
            assert_eq!(look.classes, ["box", word]);
            assert_eq!(look.fill, marking.wash);
            assert_eq!(look.outline.colour, marking.line);
            assert_eq!(look.outline.width, MARKED_WIDTH);
        }
    }

    #[test]
    fn of_the_marks_only_removed_dashes_a_box() {
        let dashes = |mark, holds| marked_box(mark, holds).outline.dashes;
        assert_eq!(dashes(Change::Added, None), None);
        assert_eq!(dashes(Change::Changed, None), None);
        assert_eq!(dashes(Change::Removed, None), Some(REMOVED_BOX_DASHES));
        assert_eq!(dashes(Change::Removed, Some(9)), Some(REMOVED_BOX_DASHES));
    }

    #[test]
    fn a_shut_container_that_is_added_or_changed_stays_dashed_as_one() {
        for mark in [Change::Added, Change::Changed] {
            let look = marked_box(mark, Some(9));
            assert_eq!(look.outline.dashes, Some(SHUT_DASHES));
        }
    }

    #[test]
    fn a_faded_box_is_grey_all_through_whatever_else_it_is() {
        let (faded, holds) = (true, Some(9));
        let look = BoxLook::of(&PlacedBox {
            faded,
            holds,
            ..a_box()
        });
        assert_eq!(look.classes, ["box"]);
        assert_eq!((look.fill, look.outline), (FADED_FILL, faded_outline()));
        assert_eq!((look.ink, look.soft_ink), (FADED_INK, FADED_SOFT_INK));
    }

    #[test]
    fn a_sign_is_a_heavier_edge_and_leaves_the_box_as_it_was() {
        let signed = |change: Change| {
            let mark = Some(Mark::Sign(change));
            BoxLook::of(&PlacedBox { mark, ..a_box() })
        };
        let added = signed(Change::Added);
        assert_eq!(added.classes, ["box", "signed", "added"]);
        assert_eq!(added.fill, WHITE);
        let line = Marking::of(Change::Added).line;
        assert_eq!(added.outline, Stroke::solid(line, MARKED_WIDTH));
        let changed = signed(Change::Changed);
        assert_eq!(changed.fill, WHITE);
        assert_eq!(changed.outline.dashes, Some(SIGNED_CHANGE_DASHES));
    }

    #[test]
    fn a_mark_shows_through_fading_and_the_writing_stays_pale() {
        let (faded, mark) = (true, Some(Mark::Full(Change::Added)));
        let look = BoxLook::of(&PlacedBox {
            faded,
            mark,
            ..a_box()
        });
        let added = Marking::of(Change::Added);
        assert_eq!((look.fill, look.outline.colour), (added.wash, added.line));
        assert_eq!((look.ink, look.soft_ink), (FADED_INK, FADED_SOFT_INK));
    }

    #[test]
    fn a_grouping_is_outlined_quietly_and_a_thing_strongly() {
        let grouping = ContainerLook::of(&a_container());
        assert_eq!(grouping.classes, ["container", "grouping"]);
        assert_eq!((grouping.fill, grouping.line), (TONE.fill, TONE.line));
        assert_eq!(grouping.line_opacity, QUIET_OUTLINE);

        let thing = ContainerLook::of(&PlacedContainer {
            grouping: false,
            ..a_container()
        });
        assert_eq!(thing.classes, ["container", "thing"]);
        assert_eq!(thing.line_opacity, STRONG_OUTLINE);
    }

    #[test]
    fn a_marked_container_is_outlined_strongly_in_its_marks_colour() {
        let mark = Some(Mark::Full(Change::Changed));
        let look = ContainerLook::of(&PlacedContainer {
            mark,
            ..a_container()
        });
        assert_eq!(look.classes, ["container", "grouping", "changed"]);
        assert_eq!(look.line, Marking::of(Change::Changed).line);
        assert_eq!(look.line_opacity, STRONG_OUTLINE);
        assert_eq!(look.fill, TONE.fill, "a container keeps its tone inside");
    }

    #[test]
    fn a_link_is_thin_and_grey_and_ends_in_an_arrow() {
        for kind in [LinkKind::Reference, LinkKind::Relationship] {
            let look = LinkLook::of(&a_link(kind, None));
            assert_eq!(look.classes, ["link"]);
            assert_eq!(look.stroke, Stroke::solid(LINK_GREY, LINK_WIDTH));
            assert_eq!(look.head, Arrowhead::Arrow);
        }
    }

    #[test]
    fn extends_is_dashed_and_ends_in_a_hollow_triangle() {
        let look = LinkLook::of(&a_link(LinkKind::Extends, None));
        assert_eq!(look.stroke.dashes, Some(EXTENDS_DASHES));
        assert_eq!(look.head, Arrowhead::Parent);
    }

    #[test]
    fn a_marked_link_is_heavier_and_in_its_marks_colour() {
        let look = LinkLook::of(&a_link(LinkKind::Extends, Some(Change::Added)));
        let added = Stroke::solid(Marking::of(Change::Added).line, MARKED_WIDTH);
        assert_eq!(look.classes, ["link", "added"]);
        assert_eq!(look.stroke, added.dashed(EXTENDS_DASHES));
        assert_eq!(look.head, Arrowhead::Parent, "it still says what it says");
    }

    #[test]
    fn a_removed_link_is_dotted_whatever_it_says() {
        for kind in [LinkKind::Extends, LinkKind::Reference] {
            let look = LinkLook::of(&a_link(kind, Some(Change::Removed)));
            assert_eq!(look.stroke.dashes, Some(REMOVED_LINK_DASHES));
        }
    }
}
