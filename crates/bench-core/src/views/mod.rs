//! The resolve step of a view (DESIGN.md §5.1): a target and a kind of view give view data, which
//! `bench-view` places and draws. Brought across from Gulliver Expert's `views.rs`, with grouping
//! by package added (§5.3). The catalogue (§5.2):
//!
//! | view | of | what |
//! |---|---|---|
//! | `text` | both | every thing with what it says and its links, as words: where a target opens |
//! | `table` | both | a model's elements, a table for each class; a schema's properties, a table for each class |
//! | `class-map` | schema | classes with their properties; a reference leaves from its row |
//! | `inheritance` | schema | `extends` only |
//! | `around` | schema | one class and what it refers to and is referred to by, to a depth |
//! | `usage` | schema | each class with how many elements the models hold of it; the unused drawn pale |
//! | `flow` | model | elements and their links |
//! | `map` | model | elements in the bands of the project's legend |
//! | `containment` | model | elements nested by one chosen link |
//! | `neighbourhood` | model | one element outwards, to a depth |
//! | `trace` | model | every path from one element to another, or everything downstream of one |
//! | `overview` | both | everything as tiles, packed |
//! | `matrix` | both | which of these link to which of those: a grid, not a picture |
//!
//! Each view is a module of its own, holding its row of the catalogue (a [`View`], called `VIEW`)
//! and, beside it, the function that makes it. [`VIEWS`] lists them, and that list is all there is
//! to say which views exist: `views` answers from it, `view` finds its view in it, and the page
//! draws its selectors from what `views` answers and holds no list of its own.
//!
//! A new view is a module with a `VIEW` and its function, and a line in [`VIEWS`].
//!
//! How a picture is made, in [`view`]:
//!
//! ```text
//! the call ──▶ Settings ──▶ the view's function ──▶ grouped ──▶ coloured ──▶ shut ──▶ placed and drawn
//!              controls.rs   one module a view       reshape.rs   colour.rs    reshape.rs   bench-view
//! ```

mod around;
mod catalogue;
mod class_map;
mod colour;
mod containment;
pub mod controls;
mod flow;
mod inheritance;
mod map;
mod matrix;
mod neighbourhood;
mod overview;
pub mod reshape;
#[cfg(test)]
mod sample;
mod table;
mod text;
mod trace;
mod usage;
mod whole;

pub use catalogue::{Catalogue, CatalogueView, Form, catalogue};
pub use controls::{CatalogueControl, Choice, Control, Start};
pub use matrix::Grid;
pub use table::{TableOf, TableRow, Tables};
pub use text::{Text, TextLine, TextLink, TextPackage, TextThing};
pub use whole::{Fit, Whole, fitted, named, whole};

use crate::Error;
use crate::compare::picture::Before;
use crate::compare::{self, Said};
use crate::kernel::Kernel;
use crate::library::{Kind, Target};
use crate::project::Project;
use crate::variant::Variant;
use bench_view::{Change, Direction, Graph, Layout, Options, Shape, Tone};
use controls::{Colour, Group, Reach, Setting, Settings};
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, HashMap};
use ts_rs::TS;

/// One row of the catalogue: a view, what it is of, what can be set about it, and what makes it.
pub struct View {
    /// What `view` takes as its `view`.
    pub name: &'static str,
    /// What a person reads for it.
    pub title: &'static str,
    /// The kinds of target it is a view of.
    pub of: &'static [Kind],
    /// What it shows, as a sentence.
    pub about: &'static str,
    /// Whether it starts from one chosen thing.
    pub focus: bool,
    /// The controls it listens to, each where it starts.
    pub controls: &'static [Setting],
    /// What makes it.
    pub show: Show,
}

/// What makes a view, and so what kind of answer it is.
pub enum Show {
    /// A picture. The function resolves the view: it gives the view data, and may change how the
    /// picture is placed and drawn. Grouping, colouring, shutting and drawing are the same for
    /// every picture and follow it.
    Picture(fn(&mut Scene) -> Result<Graph, Error>),
    /// A grid of words. The function answers it whole.
    Grid(fn(&mut Kernel, &Target) -> Result<Grid, Error>),
    /// Words, thing by thing. The function answers it whole.
    Text(fn(&mut Kernel, &Target) -> Result<Text, Error>),
    /// Tables of things. The function answers it whole.
    Tables(fn(&mut Kernel, &Target) -> Result<Tables, Error>),
    /// Words, of only the things that differ from another version: common, if none is named.
    Changes(fn(&mut Kernel, &Target) -> Result<Text, Error>),
}

impl Show {
    /// Returns the form the view's answer takes.
    pub fn form(&self) -> Form {
        match self {
            Show::Picture(_) => Form::Picture,
            Show::Grid(_) => Form::Grid,
            Show::Text(_) | Show::Changes(_) => Form::Words,
            Show::Tables(_) => Form::Tables,
        }
    }
}

/// Every view there is, in the order a person is offered them. The first of a kind of target is
/// the one a target of that kind opens in.
pub static VIEWS: &[&View] = &[
    &text::VIEW,
    &table::VIEW,
    &text::CHANGES,
    &class_map::VIEW,
    &inheritance::VIEW,
    &around::VIEW,
    &usage::VIEW,
    &flow::VIEW,
    &map::VIEW,
    &containment::VIEW,
    &neighbourhood::VIEW,
    &trace::VIEW,
    &overview::VIEW,
    &matrix::VIEW,
];

impl View {
    /// Whether the view takes any notice of a control.
    fn listens_to(&self, control: Control) -> bool {
        self.controls
            .iter()
            .any(|setting| setting.control() == control)
    }

    /// Returns the views there are of one kind of target, in the catalogue's order.
    fn of_kind(kind: Kind) -> impl Iterator<Item = &'static View> {
        VIEWS
            .iter()
            .copied()
            .filter(move |view| view.of.contains(&kind))
    }

    /// Finds a view of one kind of target by its name.
    ///
    /// # Errors
    ///
    /// [`Error::NotFound`], which lists the views there are of a target of that kind.
    fn named(kind: Kind, name: &str) -> Result<&'static View, Error> {
        View::of_kind(kind)
            .find(|view| view.name == name)
            .ok_or_else(|| {
                let known: Vec<&str> = View::of_kind(kind).map(|view| view.name).collect();
                Error::NotFound(format!(
                    "there is no view called `{name}` of a {kind}. The views of one: {}.",
                    known.join(", ")
                ))
            })
    }

    /// Returns the view a target of one kind opens in: the first of that kind in the catalogue.
    fn first(kind: Kind) -> Result<&'static View, Error> {
        View::of_kind(kind)
            .next()
            .ok_or_else(|| Error::Internal(format!("there are no views of a {kind}")))
    }
}

/// Returns the view that shows one thing of a target of this kind with what is around it.
pub fn around_a(kind: Kind) -> &'static View {
    match kind {
        Kind::Schema => &around::VIEW,
        Kind::Model => &neighbourhood::VIEW,
    }
}

/// What `view` takes: a target, a view of it, and whatever the person has set. What they have not
/// set is where the view starts, which `views` says.
#[derive(Debug, Clone, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct Ask {
    /// The schema or model to show, with its kind: `schema:@id` or `model:@id`. `library` lists
    /// them.
    pub target: Target,
    /// Which version to read: `common`, or a variant's name. `variants` lists them. Common if not
    /// said.
    #[serde(default)]
    pub variant: Variant,
    /// Which view, as `views` names them. Without one, the first: the text.
    pub view: Option<String>,
    /// A version to compare with: `common`, or a variant's name. What `variant` added, changed
    /// and removed is then marked: on a picture, and in the text and the table, which also say
    /// what was there before. The matrix is not marked.
    pub against: Option<Variant>,
    /// The thing the view starts from, for a view that starts from one: its id in full, the last
    /// part of its id, or its name.
    pub focus: Option<String>,
    /// Trace: the thing the paths end at. Without it, everything downstream of `focus`.
    pub to: Option<String>,
    /// Around a class, neighbourhood: how many links out from `focus`. 1 if not said.
    pub depth: Option<Reach>,
    /// What things are gathered into containers by: `package`, `class` (a model's elements), or
    /// `` for no grouping.
    pub group: Option<Group>,
    /// Containment: the name of the link to nest by.
    pub nest: Option<String>,
    /// `file` colours each thing by the file that says it. Without it, or with ``, by package or
    /// class.
    pub colour: Option<Colour>,
    /// The ids of the containers to draw shut, as one box each. The answer's `containers` lists
    /// what can be.
    #[serde(default)]
    pub shut: Vec<String>,
    /// Whether each box lists its properties.
    pub properties: Option<bool>,
    /// Whether the links are drawn.
    pub links: Option<bool>,
    /// Whether a schema's `extends` are drawn.
    pub extends: Option<bool>,
    /// Whether each link says its name.
    pub names: Option<bool>,
    /// How the boxes are arranged: `layered`, `mrtree` (a tree), `rectpacking` (packed), `stress`
    /// or `force`.
    pub layout: Option<Layout>,
    /// Which way the arrangement runs: `RIGHT` across, `DOWN` down.
    pub direction: Option<Direction>,
}

impl Ask {
    /// Returns the controls the person set, each with what they set it to.
    fn said(&self) -> Vec<Setting> {
        let said = [
            self.group.map(Setting::Group),
            self.colour.map(Setting::Colour),
            self.depth.map(|reach| Setting::Depth(reach.0)),
            self.layout.map(Setting::Layout),
            self.direction.map(Setting::Direction),
            self.properties.map(Setting::Properties),
            self.links.map(Setting::Links),
            self.extends.map(Setting::Extends),
            self.names.map(Setting::Names),
        ];
        said.into_iter().flatten().collect()
    }

    /// Returns the view that is asked for: the one named, or the one the target opens in.
    fn view(&self) -> Result<&'static View, Error> {
        match &self.view {
            Some(name) => View::named(self.target.kind, name),
            None => View::first(self.target.kind),
        }
    }
}

/// A picture as it is being resolved: what a view's function is given to work from, and what it
/// may change about how its picture is placed, drawn and explained.
pub struct Scene<'a> {
    /// The open project.
    pub project: &'a Project,
    /// Gulliver, with the library loaded.
    pub kernel: &'a mut Kernel,
    /// The view being made.
    pub view: &'static View,
    /// What was asked for.
    pub ask: &'a Ask,
    /// Every control, settled.
    pub settings: Settings,
    /// How the picture is to be placed and drawn. It starts as the settings have it, and a view
    /// changes what is its own to decide: an inheritance view draws `extends` whatever was set.
    pub options: Options,
    /// The choices of the controls that depend on what is in the picture.
    pub choices: BTreeMap<Control, Vec<Choice>>,
    /// What the colours mean, where the view gives its things their tones itself (a map, by its
    /// bands). Left as `None`, the picture is coloured the usual way.
    pub key: Option<Vec<Key>>,
    /// Which package each thing is in, kept from [`Scene::everything`] for grouping and colouring.
    package: HashMap<String, String>,
    /// The version the picture is compared against, when it is.
    before: Option<Before>,
}

impl<'a> Scene<'a> {
    /// Begins the picture of what is asked for, as one version of the library reads it. `None`
    /// when the view asked for is not a picture.
    ///
    /// # Errors
    ///
    /// [`Error::NotFound`] when there is no such view.
    pub fn of(
        project: &'a Project,
        kernel: &'a mut Kernel,
        ask: &'a Ask,
    ) -> Result<Option<Scene<'a>>, Error> {
        let view = ask.view()?;
        let settings = Settings::of(view, ask);
        let scene = Scene {
            project,
            kernel,
            view,
            ask,
            settings,
            options: settings.options(),
            choices: BTreeMap::new(),
            key: None,
            package: HashMap::new(),
            before: None,
        };
        Ok(matches!(view.show, Show::Picture(_)).then_some(scene))
    }

    /// Returns everything in the target, each element named by its `name`.
    ///
    /// # Errors
    ///
    /// As [`whole()`]: the target is not on the library, or cannot be read.
    pub fn everything(&mut self) -> Result<Graph, Error> {
        self.everything_named_by("name")
    }

    /// Returns everything in the target, each element named by the property `name`.
    ///
    /// # Errors
    ///
    /// As [`whole()`]: the target is not on the library, or cannot be read.
    pub fn everything_named_by(&mut self, name: &str) -> Result<Graph, Error> {
        let whole = whole(self.kernel, &self.ask.target, name)?;
        self.package = whole.package;
        Ok(whole.graph)
    }

    /// Returns the thing the view is to start from, as the person named it. `what` is the word for
    /// such a thing, `class` or `element`.
    ///
    /// # Errors
    ///
    /// [`Error::Invalid`] when none was given, which says how to give one.
    pub fn focus(&self, what: &str) -> Result<&'a str, Error> {
        let focus = self.ask.focus.as_deref().filter(|focus| !focus.is_empty());
        focus.ok_or_else(|| {
            Error::Invalid(format!(
                "{} starts from one {what}. Select one, then choose this view; or give its id as \
                 `focus`.",
                self.view.title
            ))
        })
    }
}

/// What `view` answers: a picture, a grid, words or tables. `kind` says which.
#[derive(Debug, Clone, Serialize, TS)]
#[serde(tag = "kind", rename_all = "lowercase")]
#[ts(export_to = "answers.ts")]
pub enum Shown {
    /// A view that is drawn.
    Picture(Picture),
    /// A view that is rows and columns of words.
    Grid(Grid),
    /// A view that is words, thing by thing.
    Words(Text),
    /// A view that is tables of things.
    Tables(Tables),
}

/// A view as a picture, laid out and drawn, with what the page needs beside it.
#[derive(Debug, Clone, Serialize, TS)]
#[ts(export_to = "answers.ts")]
pub struct Picture {
    /// The target that was asked about.
    pub target: String,
    /// The view's name, as `views` gives it.
    pub view: &'static str,
    /// What the picture is of, for a person to read.
    pub title: String,
    /// The picture. Each shape that stands for a thing carries the thing's id as `data-element`.
    pub svg: String,
    /// How wide the picture is, in its own units.
    pub width: f64,
    /// How high the picture is, in its own units.
    pub height: f64,
    /// How many things are drawn.
    pub things: usize,
    /// How many links are drawn.
    pub links: usize,
    /// What the colours mean.
    pub key: Vec<Key>,
    /// The choices that depend on what is in the picture, by the control they are of.
    pub choices: BTreeMap<Control, Vec<Choice>>,
    /// The ids of the containers that can be drawn shut, as `shut` takes them.
    pub containers: Vec<String>,
    /// The ids of the boxes that are only groupings (a package, a class, a band), not things to
    /// select.
    pub groups: Vec<String>,
}

/// One colour of a picture, and what it stands for.
#[derive(Debug, Clone, Serialize, TS)]
#[ts(export_to = "answers.ts")]
pub struct Key {
    /// What the colour stands for: a package, a class, a band, a file.
    pub name: String,
    /// The colour inside a box, as CSS writes it.
    pub fill: &'static str,
    /// The colour of a box's edge, as CSS writes it.
    pub line: &'static str,
}

impl Key {
    /// Returns the key's entry for one tone of the theme, and what it stands for.
    pub fn of(tone: usize, name: String) -> Key {
        let Tone { fill, line } = Tone::of(tone);
        Key { name, fill, line }
    }
}

/// Answers the `view` command: a picture with what the page needs beside it, or a grid, words or
/// tables.
///
/// # Errors
///
/// [`Error::Invalid`] when a schema is to be grouped by class, or a view that starts from one
/// thing is given none; [`Error::NotFound`] when the target, the view or the thing to start from
/// is not there; [`Error::Project`] when Gulliver cannot read the target or a map has no legend to
/// go by.
pub fn view(project: &Project, kernel: &mut Kernel, ask: &Ask) -> Result<Shown, Error> {
    match ask.view()?.show {
        Show::Grid(grid) => grid(kernel, &ask.target).map(Shown::Grid),
        Show::Text(text) | Show::Changes(text) => text(kernel, &ask.target).map(Shown::Words),
        Show::Tables(tables) => tables(kernel, &ask.target).map(Shown::Tables),
        Show::Picture(_) => drawn(project, kernel, ask, None).map(Shown::Picture),
    }
}

/// What the version a view is compared with shows of the same view: what [`compared`] marks the
/// view against.
pub enum Other {
    /// The view is not compared, or is one that is not marked.
    Nothing,
    /// A picture's view data in the other version.
    Picture(Before),
    /// The text of the other version. `None` when it has no such target.
    Words(Option<Text>),
    /// The tables of the other version. `None` when it has no such target.
    Tables(Option<Tables>),
}

impl Ask {
    /// Returns the version the view is to be compared with: the one asked for, or common for
    /// the view that shows only changes. `None` when it is not compared.
    ///
    /// # Errors
    ///
    /// [`Error::NotFound`] when there is no such view.
    pub fn compared_with(&self) -> Result<Option<Variant>, Error> {
        let only_changes = matches!(self.view()?.show, Show::Changes(_));
        Ok(self
            .against
            .clone()
            .or(only_changes.then_some(Variant::Common)))
    }
}

/// Reads the view that is asked for as the version it is compared with shows it. `after` is what
/// the things of the target say in the version on screen.
///
/// # Errors
///
/// [`Error::NotFound`] when there is no such view.
pub fn other(
    project: &Project,
    kernel: &mut Kernel,
    ask: &Ask,
    after: &Said,
) -> Result<Other, Error> {
    // A target the other version does not have shows nothing there, which is not a failure.
    Ok(match ask.view()?.show {
        Show::Grid(_) => Other::Nothing,
        Show::Text(text) | Show::Changes(text) => Other::Words(text(kernel, &ask.target).ok()),
        Show::Tables(tables) => Other::Tables(tables(kernel, &ask.target).ok()),
        Show::Picture(_) => match Scene::of(project, kernel, ask)? {
            Some(scene) => Other::Picture(Before::read(scene, after)),
            None => Other::Nothing,
        },
    })
}

/// Answers the `view` command for a view that is compared with another version: `against` is
/// that version's name, and `other` what it shows of the same view.
///
/// # Errors
///
/// As [`view()`].
pub fn compared(
    project: &Project,
    kernel: &mut Kernel,
    ask: &Ask,
    against: &Variant,
    other: Other,
) -> Result<Shown, Error> {
    let only_changes = matches!(ask.view()?.show, Show::Changes(_));
    if let Other::Picture(before) = other {
        return drawn(project, kernel, ask, Some(before)).map(Shown::Picture);
    }
    let mut shown = view(project, kernel, ask)?;
    match (&mut shown, other) {
        (Shown::Words(text), Other::Words(before)) => {
            compare::words::mark_text(text, before);
            text.against = Some(against.to_string());
            if only_changes {
                compare::words::only_changed(text);
                text.view = text::CHANGES.name;
                text.title = format!("{} of {}", text::CHANGES.title, ask.target.id);
            }
        }
        (Shown::Tables(tables), Other::Tables(before)) => {
            compare::words::mark_tables(tables, before);
            tables.against = Some(against.to_string());
        }
        _ => {}
    }
    Ok(shown)
}

/// Draws a view that is a picture, marked with how it differs from another version when one is
/// given.
///
/// # Errors
///
/// As [`view()`], and [`Error::Invalid`] when the view is not a picture.
pub fn drawn(
    project: &Project,
    kernel: &mut Kernel,
    ask: &Ask,
    before: Option<Before>,
) -> Result<Picture, Error> {
    let Some(mut scene) = Scene::of(project, kernel, ask)? else {
        return Err(Error::Invalid(format!(
            "`{}` is not a picture, and cannot be drawn.",
            ask.view()?.name
        )));
    };
    scene.before = before;
    picture(scene)
}

/// Resolves a picture's view as one version of the library reads it, before it is grouped,
/// coloured or placed, with the package of each of its things.
///
/// # Errors
///
/// As the view's own: the target is not there, or the thing it starts from is not.
pub fn resolved(mut scene: Scene) -> Result<(Graph, HashMap<String, String>), Error> {
    let Show::Picture(resolve) = scene.view.show else {
        return Ok(Default::default());
    };
    let graph = resolve(&mut scene)?;
    Ok((graph, scene.package))
}

/// What the marks of a comparison mean, as entries of a picture's key.
fn marks_key() -> Vec<Key> {
    let entry = |name: &str, mark: Change| {
        let Tone { fill, line } = Tone::marked(mark);
        Key {
            name: name.to_string(),
            fill,
            line,
        }
    };
    vec![
        entry("added", Change::Added),
        entry("changed", Change::Changed),
        entry("removed", Change::Removed),
    ]
}

/// Makes a picture: resolves the view, then groups, colours, shuts, places and draws it.
fn picture(mut scene: Scene) -> Result<Picture, Error> {
    let Show::Picture(resolve) = scene.view.show else {
        return Err(Error::Internal(
            "a view that is not a picture was drawn".into(),
        ));
    };
    let (target, settings) = (&scene.ask.target, scene.settings);
    if target.kind == Kind::Schema && settings.group == Group::Class {
        return Err(Error::Invalid(
            "a schema's classes cannot be grouped by class. Group by `package`, or by nothing."
                .into(),
        ));
    }
    let mut resolved = resolve(&mut scene)?;
    let compared = scene.before.take();
    if let Some(before) = &compared {
        compare::picture::mark(&mut resolved, before);
        // A thing that was removed is grouped and coloured as it was.
        for (id, package) in &before.package {
            let known = scene.package.entry(id.clone());
            known.or_insert_with(|| package.clone());
        }
    }
    // Grouping by class takes the class off each element, so the classes are read first.
    let classes = reshape::classes(&resolved);
    let mut graph = match settings.group {
        Group::Package => reshape::by_package(resolved, &scene.package),
        Group::Class => reshape::by_class(resolved),
        Group::Nothing => resolved,
    };
    // A thing keeps its colour from one view to the next: a schema's classes are coloured by
    // package however they are grouped, and a model's elements by class unless grouped by package.
    let by_package = target.kind == Kind::Schema || settings.group == Group::Package;
    let mut key = match (settings.colour, scene.key.take()) {
        (Colour::File, _) => colour::by_file(scene.project, scene.kernel, target, &mut graph)?,
        (Colour::Usual, Some(own)) => own,
        (Colour::Usual, None) if by_package => colour::by_name(&mut graph, &scene.package),
        (Colour::Usual, None) => colour::by_name(&mut graph, &classes),
    };
    if compared.is_some() {
        key.extend(marks_key());
    }
    let (mut containers, mut groups) = (Vec::new(), Vec::new());
    graph.walk(&mut |node| {
        if !node.children.is_empty() {
            containers.push(node.id.clone());
        }
        if node.grouping {
            groups.push(node.id.clone());
        }
    });
    let shown = reshape::collapsed(graph, &scene.ask.shut);
    let placed = bench_view::placed(&shown, &scene.options)
        .map_err(|problem| Error::Internal(problem.to_string()))?;
    let (things, links) = counted(&placed.shapes);
    Ok(Picture {
        target: target.to_string(),
        view: scene.view.name,
        title: format!("{} of {}", scene.view.title, target.id),
        svg: bench_view::draw::svg(&placed),
        width: placed.width,
        height: placed.height,
        things,
        links,
        key,
        choices: scene.choices,
        containers,
        groups,
    })
}

/// Counts the things and the links among a picture's shapes. A container that is only a grouping
/// is not a thing.
fn counted(shapes: &[Shape]) -> (usize, usize) {
    let (mut things, mut links) = (0, 0);
    for shape in shapes {
        match shape {
            Shape::Box(_) => things += 1,
            Shape::Link(_) => links += 1,
            Shape::Container(container) => things += usize::from(!container.grouping),
        }
    }
    (things, links)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::HashSet;

    #[test]
    fn every_view_has_a_name_of_its_own_and_sets_a_control_once() {
        let mut names = HashSet::new();
        for view in VIEWS {
            assert!(
                names.insert(view.name),
                "two views are called {}",
                view.name
            );
            assert!(!view.of.is_empty(), "{} is a view of nothing", view.name);
            let mut controls = HashSet::new();
            for setting in view.controls {
                assert!(
                    controls.insert(setting.control() as usize),
                    "{} lists {:?} twice",
                    view.name,
                    setting.control()
                );
            }
        }
    }

    #[test]
    fn a_target_opens_in_the_first_view_of_its_kind() {
        assert_eq!(View::first(Kind::Schema).unwrap().name, "text");
        assert_eq!(View::first(Kind::Model).unwrap().name, "text");
        assert!(View::named(Kind::Schema, "flow").is_err());
    }
}
