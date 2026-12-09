//! What a person can set about a view: the controls, the values each can take, and how what was
//! said in a call is settled against where a view starts.
//!
//! A view lists the controls it listens to as [`Setting`]s, each holding where that control starts.
//! `views` answers them as [`CatalogueControl`]s, which is all the page knows of them. `view` reads
//! what a person set (an [`Ask`]) and [`Settings::of`] settles the two: what was said, where the
//! view listens for it, and where the view starts otherwise.

use super::{Ask, View};
use crate::library::Kind;
use bench_view::{Direction, Layout, Options};
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};
use serde_json::Value;
use ts_rs::TS;

/// Something a person can set about a view. Its name in lower case is the argument of `view` that
/// sets it.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize, TS)]
#[serde(rename_all = "lowercase")]
#[ts(export_to = "answers.ts", rename_all = "lowercase")]
pub enum Control {
    /// What things are gathered into containers by.
    Group,
    /// What a thing's colour says of it.
    Colour,
    /// The link that containment nests by.
    Nest,
    /// Where a trace ends.
    To,
    /// How many links out from the thing a view starts from.
    Depth,
    /// How the boxes are arranged.
    Layout,
    /// Which way the arrangement runs.
    Direction,
    /// Whether each box lists its properties.
    Properties,
    /// Whether the links are drawn.
    Links,
    /// Whether a schema's `extends` are drawn.
    Extends,
    /// Whether each link says its name.
    Names,
}

impl Control {
    /// Returns what a person reads beside the control.
    pub fn title(self) -> &'static str {
        match self {
            Control::Group => "Group by",
            Control::Colour => "Colour by",
            Control::Nest => "Nest by",
            Control::To => "To",
            Control::Depth => "Reach",
            Control::Layout => "Layout",
            Control::Direction => "Direction",
            Control::Properties => "Properties",
            Control::Links => "Links",
            Control::Extends => "Extends",
            Control::Names => "Link names",
        }
    }
}

/// What the things of a view are gathered into containers by.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
pub enum Group {
    /// Things of one package together.
    #[serde(rename = "package")]
    Package,
    /// A model's elements of one class together.
    #[serde(rename = "class")]
    Class,
    /// No containers.
    #[serde(rename = "")]
    Nothing,
}

/// What a thing's colour says of it.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
pub enum Colour {
    /// Its package; or its class, where a model is not grouped by package.
    #[serde(rename = "")]
    Usual,
    /// The file that says it.
    #[serde(rename = "file")]
    File,
}

/// A value that is one of several a person chooses between.
trait OneOf: Copy + Serialize + 'static {
    /// Every value, in the order a person is offered them.
    const ALL: &'static [Self];

    /// Returns what a person reads for this value.
    fn title(self) -> &'static str;

    /// Returns the value as `views` offers it: the word `view` takes for it, and its title.
    fn choice(self) -> Choice {
        Choice {
            value: word(self),
            title: self.title().to_string(),
        }
    }
}

impl OneOf for Group {
    const ALL: &'static [Group] = &[Group::Package, Group::Class, Group::Nothing];

    fn title(self) -> &'static str {
        match self {
            Group::Package => "Package",
            Group::Class => "Class",
            Group::Nothing => "Nothing",
        }
    }
}

impl OneOf for Colour {
    const ALL: &'static [Colour] = &[Colour::Usual, Colour::File];

    fn title(self) -> &'static str {
        match self {
            Colour::Usual => "Package or class",
            Colour::File => "The file that says it",
        }
    }
}

impl OneOf for Layout {
    const ALL: &'static [Layout] = Layout::ALL;

    fn title(self) -> &'static str {
        match self {
            Layout::Layered => "Layered",
            Layout::Tree => "Tree",
            Layout::Packed => "Packed",
            Layout::Stress => "Stress",
            Layout::Force => "Force",
        }
    }
}

impl OneOf for Direction {
    const ALL: &'static [Direction] = Direction::ALL;

    fn title(self) -> &'static str {
        match self {
            Direction::Right => "Across",
            Direction::Down => "Down",
        }
    }
}

/// Returns the word a value is written as in a call. It is what the value serialises to, so what
/// `views` offers is always what `view` reads.
fn word(value: impl Serialize) -> String {
    match serde_json::to_value(value) {
        Ok(Value::String(word)) => word,
        _ => String::new(),
    }
}

/// The furthest a view reaches from the thing it starts from, in links.
const FURTHEST: usize = 6;
/// The reaches a person is offered.
const REACHES: std::ops::RangeInclusive<usize> = 1..=3;

/// How many links out a view reaches, as a call gives it: a number, or a number written as text,
/// which is what a selector on the page gives.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize, JsonSchema)]
#[serde(try_from = "Written")]
#[schemars(with = "Written")]
pub struct Reach(pub usize);

/// A number as a call may write it.
#[derive(Deserialize, JsonSchema)]
#[serde(
    untagged,
    expecting = "a whole number of links, as a number or as text"
)]
enum Written {
    /// As a number.
    Number(usize),
    /// As text.
    Text(String),
}

impl TryFrom<Written> for Reach {
    type Error = String;

    /// Reads the number, whichever way it was written.
    fn try_from(written: Written) -> Result<Reach, String> {
        match written {
            Written::Number(links) => Ok(Reach(links)),
            Written::Text(text) => match text.parse() {
                Ok(links) => Ok(Reach(links)),
                Err(_) => Err(format!("`{text}` is not a whole number of links")),
            },
        }
    }
}

/// One control set to a value. A view lists the controls it listens to this way, each where it
/// starts; and what a person said in a call is read as these.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Setting {
    /// Gather things by this.
    Group(Group),
    /// Colour things by this.
    Colour(Colour),
    /// Nest by a link. Which links there are depends on the picture, so a view starts at none and
    /// reads the one chosen from the call.
    Nest,
    /// End a trace at a thing. Which things it can end at depends on the picture, so a view starts
    /// at none and reads the one chosen from the call.
    To,
    /// Reach this many links out.
    Depth(usize),
    /// Arrange the boxes this way.
    Layout(Layout),
    /// Run the arrangement this way.
    Direction(Direction),
    /// List each box's properties, or not.
    Properties(bool),
    /// Draw the links, or not.
    Links(bool),
    /// Draw a schema's `extends`, or not.
    Extends(bool),
    /// Write each link's name, or not.
    Names(bool),
}

impl Setting {
    /// Returns the control this sets.
    pub fn control(self) -> Control {
        match self {
            Setting::Group(_) => Control::Group,
            Setting::Colour(_) => Control::Colour,
            Setting::Nest => Control::Nest,
            Setting::To => Control::To,
            Setting::Depth(_) => Control::Depth,
            Setting::Layout(_) => Control::Layout,
            Setting::Direction(_) => Control::Direction,
            Setting::Properties(_) => Control::Properties,
            Setting::Links(_) => Control::Links,
            Setting::Extends(_) => Control::Extends,
            Setting::Names(_) => Control::Names,
        }
    }

    /// Describes the control as a view of a target of this kind offers it, starting where this
    /// setting has it.
    pub fn offered(self, of: Kind) -> CatalogueControl {
        let control = self.control();
        match self {
            Setting::Group(starts) => {
                // A schema has no classes of elements to group by.
                let offered = Group::ALL
                    .iter()
                    .filter(|group| !(of == Kind::Schema && **group == Group::Class));
                let choices = offered.map(|group| group.choice()).collect();
                CatalogueControl::one_of(control, choices, word(starts))
            }
            Setting::Colour(starts) => CatalogueControl::chosen(control, starts),
            Setting::Layout(starts) => CatalogueControl::chosen(control, starts),
            Setting::Direction(starts) => CatalogueControl::chosen(control, starts),
            Setting::Depth(starts) => {
                let choices = REACHES.map(reach).collect();
                CatalogueControl::one_of(control, choices, starts.to_string())
            }
            Setting::Nest => CatalogueControl::asked(control, "Nothing"),
            Setting::To => CatalogueControl::asked(control, "Everything downstream"),
            Setting::Properties(on)
            | Setting::Links(on)
            | Setting::Extends(on)
            | Setting::Names(on) => CatalogueControl::tick(control, on),
        }
    }
}

/// Returns a reach as a person is offered it.
fn reach(links: usize) -> Choice {
    let steps = if links == 1 { "step" } else { "steps" };
    Choice {
        value: links.to_string(),
        title: format!("{links} {steps}"),
    }
}

/// One thing a person can set about a view, as `views` answers it.
#[derive(Debug, Clone, Serialize, TS)]
#[ts(export_to = "answers.ts")]
pub struct CatalogueControl {
    /// The argument of `view` that it sets.
    pub name: Control,
    /// What a person reads beside it.
    pub title: &'static str,
    /// What it can be set to. A control that is on or off has none.
    pub choices: Vec<Choice>,
    /// Whether it is on or off.
    pub tick: bool,
    /// Whether more choices come with the picture, because they depend on what is in it.
    pub asked: bool,
    /// Where the view starts it.
    pub starts: Start,
}

impl CatalogueControl {
    /// Describes a control that is one of `choices`.
    fn one_of(name: Control, choices: Vec<Choice>, starts: String) -> CatalogueControl {
        CatalogueControl {
            name,
            title: name.title(),
            choices,
            tick: false,
            asked: false,
            starts: Start::Is(starts),
        }
    }

    /// Describes a control that is one of every value of its type.
    fn chosen<T: OneOf>(name: Control, starts: T) -> CatalogueControl {
        let choices = T::ALL.iter().map(|value| value.choice()).collect();
        CatalogueControl::one_of(name, choices, word(starts))
    }

    /// Describes a control whose choices come with the picture. It starts at none of them, which
    /// a person reads as `nothing`.
    fn asked(name: Control, nothing: &str) -> CatalogueControl {
        let none = Choice {
            value: String::new(),
            title: nothing.to_string(),
        };
        CatalogueControl {
            asked: true,
            ..CatalogueControl::one_of(name, vec![none], String::new())
        }
    }

    /// Describes a control that is on or off.
    fn tick(name: Control, on: bool) -> CatalogueControl {
        CatalogueControl {
            name,
            title: name.title(),
            choices: Vec::new(),
            tick: true,
            asked: false,
            starts: Start::Tick(on),
        }
    }
}

/// One value a control can be set to.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, TS)]
#[ts(export_to = "answers.ts")]
pub struct Choice {
    /// What `view` takes.
    pub value: String,
    /// What a person reads.
    pub title: String,
}

/// Where a view starts one of its controls, until the person says otherwise.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, TS)]
#[serde(untagged)]
#[ts(export_to = "answers.ts")]
pub enum Start {
    /// For a control that is on or off: which.
    Tick(bool),
    /// For a control that is one of several: the value of the choice.
    Is(String),
}

/// Every control settled for one picture: what the person said, or where the view starts.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Settings {
    /// What things are gathered by.
    pub group: Group,
    /// What things are coloured by.
    pub colour: Colour,
    /// How many links out from the thing the view starts from.
    pub depth: usize,
    /// How the boxes are arranged.
    pub layout: Layout,
    /// Which way the arrangement runs.
    pub direction: Direction,
    /// Whether each box lists its properties.
    pub properties: bool,
    /// Whether the links are drawn.
    pub links: bool,
    /// Whether a schema's `extends` are drawn.
    pub extends: bool,
    /// Whether each link says its name.
    pub names: bool,
}

impl Settings {
    /// What a view is drawn with where it listens to no control.
    const UNHEARD: Settings = Settings {
        group: Group::Nothing,
        colour: Colour::Usual,
        depth: 1,
        layout: Layout::Layered,
        direction: Direction::Right,
        properties: false,
        links: true,
        extends: false,
        names: true,
    };

    /// Settles every control for one picture: where the view starts each control it listens to,
    /// then what the person said of those. What is said of a control the view does not listen to
    /// changes nothing.
    pub fn of(view: &View, ask: &Ask) -> Settings {
        let mut settings = Settings::UNHEARD;
        for starts in view.controls {
            settings.set(*starts);
        }
        for said in ask.said() {
            if view.listens_to(said.control()) {
                settings.set(said);
            }
        }
        settings
    }

    /// Takes one setting.
    fn set(&mut self, setting: Setting) {
        match setting {
            Setting::Group(group) => self.group = group,
            Setting::Colour(colour) => self.colour = colour,
            Setting::Depth(depth) => self.depth = depth.clamp(1, FURTHEST),
            Setting::Layout(layout) => self.layout = layout,
            Setting::Direction(direction) => self.direction = direction,
            Setting::Properties(on) => self.properties = on,
            Setting::Links(on) => self.links = on,
            Setting::Extends(on) => self.extends = on,
            Setting::Names(on) => self.names = on,
            // The view reads these from the call itself: see `Setting`.
            Setting::Nest | Setting::To => {}
        }
    }

    /// Returns how the view engine is to place and draw a picture with these settings.
    pub fn options(&self) -> Options {
        Options {
            rows: self.properties,
            references: self.links,
            extends: self.extends,
            labels: self.names,
            layout: self.layout,
            direction: self.direction,
            ..Options::default()
        }
    }
}

#[cfg(test)]
mod tests {
    use super::super::VIEWS;
    use super::*;

    #[test]
    fn a_choice_is_offered_as_the_word_a_call_takes_for_it() {
        let words = |control: CatalogueControl| -> Vec<String> {
            control
                .choices
                .into_iter()
                .map(|choice| choice.value)
                .collect()
        };
        assert_eq!(
            words(Setting::Group(Group::Package).offered(Kind::Model)),
            ["package", "class", ""]
        );
        assert_eq!(
            words(Setting::Group(Group::Package).offered(Kind::Schema)),
            ["package", ""],
            "a schema has no classes of elements to group by"
        );
        assert_eq!(
            words(Setting::Layout(Layout::Layered).offered(Kind::Model)),
            ["layered", "mrtree", "rectpacking", "stress", "force"]
        );
        assert_eq!(
            words(Setting::Direction(Direction::Down).offered(Kind::Model)),
            ["RIGHT", "DOWN"]
        );
        for value in ["layered", "mrtree", "rectpacking", "stress", "force"] {
            assert!(serde_json::from_value::<Layout>(value.into()).is_ok());
        }
    }

    #[test]
    fn a_control_starts_at_one_of_its_choices() {
        for view in VIEWS {
            for kind in view.of {
                for setting in view.controls {
                    let offered = setting.offered(*kind);
                    match &offered.starts {
                        Start::Tick(_) => assert!(offered.tick && offered.choices.is_empty()),
                        Start::Is(value) => assert!(
                            offered.choices.iter().any(|choice| choice.value == *value),
                            "{} starts {:?} at `{value}`, which is not one of its choices",
                            view.name,
                            offered.name
                        ),
                    }
                }
            }
        }
    }

    #[test]
    fn what_is_said_counts_only_where_the_view_listens() {
        let said: Ask = serde_json::from_value(serde_json::json!({
            "target": "model:@m", "group": "class", "direction": "DOWN", "depth": 40, "links": false
        }))
        .unwrap();
        let flow = Settings::of(&super::super::flow::VIEW, &said);
        assert_eq!(
            (flow.group, flow.direction, flow.links, flow.depth),
            (Group::Class, Direction::Down, false, 1),
            "the flow does not listen for a depth"
        );
        let near = Settings::of(&super::super::neighbourhood::VIEW, &said);
        assert_eq!(
            (near.group, near.direction, near.links, near.depth),
            (Group::Nothing, Direction::Down, true, FURTHEST),
            "a neighbourhood has no grouping and always draws its links; a reach has a limit"
        );
    }
}
