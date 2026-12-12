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
//! | `rows` | both | what a query answers, when the selection is a query |
//!
//! Any of them is of everything in the target, or of a selection of it ([`select`]): which things
//! are kept is settled once, before the view, and is the same for every view.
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
//! the call ──▶ Settings ──▶ the view's function ──▶ grouped ──▶ coloured ──▶ held ──▶ placed and drawn
//!              controls.rs   one module a view       reshape.rs   colour.rs    budget.rs    bench-view
//! ```

mod around;
mod beside;
mod budget;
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
mod rows;
#[cfg(test)]
mod sample;
pub mod select;
mod table;
mod text;
mod trace;
mod usage;
mod versions;
mod whole;

pub use beside::Beside;
pub use budget::{BUDGET, Budget, Kept, Over};
pub use catalogue::{Catalogue, CatalogueView, Form, catalogue};
pub use controls::{CatalogueControl, Choice, Control, Start};
pub use matrix::{Cell, Grid};
pub use select::{Chosen, Select, Selectable, Selected, selectable};
pub use table::{TableOf, TableRow, Tables};
pub use text::{NOT_ON_THE_MAP, Text, TextLine, TextLink, TextSection, TextThing, ToldBy};
pub use versions::{Against, Marking, Versions};
pub use whole::{Fit, Whole, fitted, in_full, named, whole};

use crate::Error;
use crate::compare::picture::Before;
use crate::compare::{self, Comparison, Said};
use crate::kernel::Kernel;
use crate::legend::Legend;
use crate::library::{Kind, Target};
use crate::project::Project;
use crate::variant::Variant;
use bench_view::{Change, Direction, Graph, Layout, Options, Shape, Tone};
use budget::{Asked, Held, Listing};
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
    Grid(fn(&Whole, &Target) -> Grid),
    /// Words, thing by thing. The function words everything in the target, in the order of the
    /// legend's bands when it is given one that places any of it.
    Text(Worded),
    /// Tables of things. The function makes them from everything in the target.
    Tables(fn(&Whole, &Target) -> Tables),
    /// Words, of only the things that differ from another version: common, if none is named.
    /// The function words everything; the comparison marks it, and what is the same is left out.
    Changes(Worded),
    /// What a query answers, as a table: a view of a selection that is a query, and of no other.
    Rows,
}

/// What puts a target into words: everything in it, and the project's legend if it has one.
pub type Worded = fn(&Whole, &Target, Option<&Legend>) -> Text;

impl Show {
    /// Returns the form the view's answer takes.
    pub fn form(&self) -> Form {
        match self {
            Show::Picture(_) => Form::Picture,
            Show::Grid(_) => Form::Grid,
            Show::Text(_) | Show::Changes(_) => Form::Words,
            Show::Tables(_) | Show::Rows => Form::Tables,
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
    &rows::VIEW,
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
    pub fn named(kind: Kind, name: &str) -> Result<&'static View, Error> {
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
#[schemars(transform = needs_no_target)]
pub struct Ask {
    /// The schema or model to show, with its kind: `schema:@id` or `model:@id`. `library` lists
    /// them. It must be given unless `saved` is.
    pub target: Target,
    /// Which version to read: `common`, or a variant's name. `variants` lists them. Common if not
    /// said.
    #[serde(default)]
    pub variant: Variant,
    /// Which view, as `views` names them. Without one, the first: the text.
    pub view: Option<String>,
    /// A saved view, by name, as `saved-views` lists them. What it kept is asked for: what it is
    /// of, so that `target` need not be said, its selection, its view and what was set. Anything
    /// else said here stands in place of what it kept.
    pub saved: Option<String>,
    /// A version to compare with: `common`, or a variant's name. What `variant` added, changed
    /// and removed is then marked: on a picture, and in the text and the table, which also say
    /// what was there before. The matrix is not marked.
    pub against: Option<Variant>,
    /// The thing the view starts from, for a view that starts from one: its id in full, the last
    /// part of its id, or its name.
    pub focus: Option<String>,
    /// Which things the view keeps, said one of three ways: by a form, by a SPARQL SELECT, or by
    /// one of Gulliver's viewpoints. Links are kept between the things kept. Without it, the view
    /// is of everything. `selectable` lists what a selection can name.
    pub select: Option<Select>,
    /// With `select`, in a picture: how many links out from the things kept to draw as well,
    /// faded, so that what was kept is seen in its setting. None if not said.
    pub around: Option<Reach>,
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
    /// what can be. Not said, the view chooses: none, unless the picture is over the budget that
    /// `views` reports, when it is every one. `[]` draws everything open, whatever its size. Ids
    /// that name no container of this picture say nothing of it.
    pub shut: Option<Vec<String>>,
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

/// Says in the schema of what `view` takes that `target` need not be given: a call that names a
/// saved view takes its target from it. A call that names neither is refused when it is read.
fn needs_no_target(schema: &mut schemars::Schema) {
    if let Some(needed) = schema
        .get_mut("required")
        .and_then(|needed| needed.as_array_mut())
    {
        needed.retain(|name| name != "target");
    }
}

impl Ask {
    /// Returns what asks for a view of a target as it starts, with nothing set: the view named,
    /// or the first, starting from `focus` if it starts from one thing.
    pub fn of(target: &Target, variant: &Variant, view: Option<&str>, focus: Option<&str>) -> Ask {
        Ask {
            target: target.clone(),
            variant: variant.clone(),
            view: view.map(str::to_string),
            saved: None,
            focus: focus.map(str::to_string),
            against: None,
            select: None,
            around: None,
            to: None,
            depth: None,
            group: None,
            nest: None,
            colour: None,
            shut: None,
            properties: None,
            links: None,
            extends: None,
            names: None,
            layout: None,
            direction: None,
        }
    }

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

    /// Reads which things the view keeps, as one version of the library has the target. `None`
    /// when no selection was asked for, and the view is of everything.
    ///
    /// # Errors
    ///
    /// As [`Chosen::of`]: what the selection names is not there, or its query cannot be run.
    pub fn kept(&self, kernel: &mut Kernel) -> Result<Option<Chosen>, Error> {
        let kept = |select| Chosen::of(kernel, &self.target, select, self.around);
        self.select.as_ref().map(kept).transpose()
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
    /// What the selection kept, when there is one: [`Scene::everything`] gives no more.
    kept: Option<Chosen>,
}

impl<'a> Scene<'a> {
    /// Begins the picture of what is asked for, as one version of the library reads it.
    ///
    /// # Errors
    ///
    /// [`Error::NotFound`] when there is no such view.
    pub fn of(
        project: &'a Project,
        kernel: &'a mut Kernel,
        ask: &'a Ask,
    ) -> Result<Scene<'a>, Error> {
        let view = ask.view()?;
        let settings = Settings::of(view, ask);
        Ok(Scene {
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
            kept: None,
        })
    }

    /// Says what the selection kept: the picture is then of that, in its setting.
    pub fn of_only(mut self, kept: Option<Chosen>) -> Scene<'a> {
        self.kept = kept;
        self
    }

    /// Returns everything in the target, each element named by its `name`: or, of a selection,
    /// everything it kept.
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
        let mut whole = whole(self.kernel, &self.ask.target, name)?;
        if let Some(kept) = &self.kept {
            kept.in_its_setting(&mut whole);
        }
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
    /// The ids of the containers that are drawn shut: those asked for, or those the view chose.
    pub shut: Vec<String>,
    /// What was done to the picture, where it was over the budget: see `views`.
    pub over: Option<Over>,
    /// The ids of the boxes that are only groupings (a package, a class, a band), not things to
    /// select.
    pub groups: Vec<String>,
    /// Which version this is of, and what it is set beside. What is marked on the picture is
    /// listed here as well.
    pub versions: Versions,
    /// How much the selection kept, when the view was given one.
    pub selected: Option<Selected>,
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

impl Shown {
    /// Returns the name of the view this is an answer of, as `views` gives it.
    pub fn view(&self) -> &'static str {
        match self {
            Shown::Picture(picture) => picture.view,
            Shown::Grid(grid) => grid.view,
            Shown::Words(text) => text.view,
            Shown::Tables(tables) => tables.view,
        }
    }

    /// Says which versions the view is of, and how much its selection kept.
    fn of(mut self, versions: Versions, selected: Option<Selected>) -> Shown {
        let (of, kept) = match &mut self {
            Shown::Picture(picture) => (&mut picture.versions, &mut picture.selected),
            Shown::Grid(grid) => (&mut grid.versions, &mut grid.selected),
            Shown::Words(text) => (&mut text.versions, &mut text.selected),
            Shown::Tables(tables) => (&mut tables.versions, &mut tables.selected),
        };
        (*of, *kept) = (versions, selected);
        self
    }
}

/// Answers the `view` command: a picture with what the page needs beside it, or a grid, words or
/// tables. `kernel` is Gulliver reading the version on screen, and `beside` the version the view
/// is set beside, already read: see [`Ask::set_beside`].
///
/// # Errors
///
/// [`Error::Invalid`] when a schema is to be grouped by class, or a view that starts from one
/// thing is given none; [`Error::NotFound`] when the target, the view or the thing to start from
/// is not there; [`Error::Project`] when Gulliver cannot read the target or a map has no legend to
/// go by.
pub fn view(
    project: &Project,
    kernel: &mut Kernel,
    ask: &Ask,
    beside: Option<Beside>,
) -> Result<Shown, Error> {
    let target = &ask.target;
    let kept = ask.kept(kernel)?;
    let comparison = match &beside {
        Some(beside) => beside.comparison(&Said::of(kernel, target)?, kept.as_ref()),
        None => Comparison::default(),
    };
    let versions = Versions::of(ask, beside.as_ref(), &comparison);
    let selected = kept.as_ref().map(Chosen::selected);
    let shown = match ask.view()?.show {
        Show::Grid(grid) => {
            let mut grid = grid(&everything(kernel, target, kept.as_ref())?, target);
            if let Some(beside) = &beside {
                grid.set_beside(beside.grid(), beside.marking);
            }
            Shown::Grid(grid)
        }
        Show::Picture(_) => {
            let mut scene = Scene::of(project, kernel, ask)?.of_only(kept);
            scene.before = beside.map(|beside| beside.picture(comparison));
            picture(scene)?
        }
        Show::Rows => Shown::Tables(rows::rows(
            kept.as_ref(),
            &in_full(kernel, target)?,
            target,
        )?),
        Show::Text(words) | Show::Changes(words) => {
            let whole = everything(kernel, target, kept.as_ref())?;
            let legend = legend_of(project, target);
            let told = Told {
                words,
                target,
                legend: legend.as_ref(),
            };
            let mut text = told.worded(&whole, beside, &comparison);
            if matches!(ask.view()?.show, Show::Changes(_)) {
                compare::words::only_changed(&mut text);
            }
            Shown::Words(text)
        }
        Show::Tables(tables) => {
            let whole = everything(kernel, target, kept.as_ref())?;
            Shown::Tables(tabled(tables, &whole, target, beside, &comparison))
        }
    };
    Ok(shown.of(versions, selected))
}

/// Reads everything in a target with every word kept: or, of a selection, everything it kept.
/// What words, tables and a grid are made from.
///
/// # Errors
///
/// As [`whole()`].
pub fn everything(
    kernel: &mut Kernel,
    target: &Target,
    kept: Option<&Chosen>,
) -> Result<Whole, Error> {
    let mut whole = in_full(kernel, target)?;
    if let Some(kept) = kept {
        kept.alone(&mut whole);
    }
    Ok(whole)
}

/// Returns the legend a model's text is told by: the project's, when it has one that can be
/// read. A schema is told by its packages.
fn legend_of(project: &Project, target: &Target) -> Option<Legend> {
    match target.kind {
        Kind::Model => Legend::of(project).ok(),
        Kind::Schema => None,
    }
}

/// How one target is put into words.
struct Told<'a> {
    words: Worded,
    target: &'a Target,
    legend: Option<&'a Legend>,
}

impl Told<'_> {
    /// Puts the target into words, then marks or signs them with how they differ from the
    /// version they are set beside, when there is one.
    fn worded(&self, whole: &Whole, beside: Option<Beside>, comparison: &Comparison) -> Text {
        let words = |whole: &Whole| (self.words)(whole, self.target, self.legend);
        let mut text = words(whole);
        match beside.as_ref().map(|beside| beside.marking) {
            Some(Marking::Full) => {
                let before = beside.as_ref().and_then(Beside::whole);
                compare::words::mark_text(&mut text, before.map(words), comparison);
            }
            Some(Marking::Signs) => compare::words::sign_text(&mut text, comparison),
            None => {}
        }
        text
    }
}

/// Puts a target into tables, then marks or signs them as [`Told::worded`] does words.
fn tabled(
    tables: fn(&Whole, &Target) -> Tables,
    whole: &Whole,
    target: &Target,
    beside: Option<Beside>,
    comparison: &Comparison,
) -> Tables {
    let mut shown = tables(whole, target);
    match beside.as_ref().map(|beside| beside.marking) {
        Some(Marking::Full) => {
            let before = beside.as_ref().and_then(Beside::whole);
            let before = before.map(|whole| tables(whole, target));
            compare::words::mark_tables(&mut shown, before, comparison);
        }
        Some(Marking::Signs) => compare::words::sign_tables(&mut shown, comparison),
        None => {}
    }
    shown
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

/// Makes a picture: resolves the view, marks it, groups and colours it, holds it to the budget,
/// and places and draws it. A picture that is too much to draw even folded is answered as tables.
fn picture(mut scene: Scene) -> Result<Shown, Error> {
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
    let marking = marked(&mut scene, &mut resolved);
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
    let named = if by_package { &scene.package } else { &classes };
    let mut key = match (settings.colour, scene.key.take()) {
        (Colour::File, _) => colour::by_file(scene.project, scene.kernel, target, &mut graph)?,
        (Colour::Usual, Some(own)) => own,
        (Colour::Usual, None) => colour::by_name(&mut graph, named),
    };
    if marking == Some(Marking::Full) {
        key.extend(marks_key());
    }
    let Boxes { containers, groups } = Boxes::of(&graph);
    let title = format!("{} of {}", scene.view.title, target.id);
    let asked = Asked {
        shut: scene.ask.shut.as_deref(),
        options: &scene.options,
        containers: &containers,
    };
    let (shown, shut, over) = match budget::held(graph, &asked) {
        Held::Drawn { graph, shut, over } => (graph, shut, over),
        Held::Listed { graph, over } => {
            let listing = Listing {
                target: target.to_string(),
                view: scene.view.name,
                title,
                row: target.kind.thing(),
                under: named,
            };
            return Ok(Shown::Tables(listing.of(&graph, over)));
        }
    };
    let placed = bench_view::placed(&shown, &scene.options)
        .map_err(|problem| Error::Internal(problem.to_string()))?;
    let (things, links) = counted(&placed.shapes);
    Ok(Shown::Picture(Picture {
        target: target.to_string(),
        view: scene.view.name,
        title,
        svg: bench_view::draw::svg(&placed),
        width: placed.width,
        height: placed.height,
        things,
        links,
        key,
        choices: scene.choices,
        containers,
        shut,
        over,
        groups,
        versions: Versions::default(),
        selected: None,
    }))
}

/// Marks a resolved picture with how it differs from the version the scene is set beside, and
/// returns how much of the difference it now shows. In full, what was removed is drawn in, and
/// is grouped and coloured as it was; else only what was added or changed is signed.
fn marked(scene: &mut Scene, resolved: &mut Graph) -> Option<Marking> {
    let before = scene.before.take()?;
    match before.marking {
        Marking::Full => {
            compare::picture::mark(resolved, &before);
            for (id, package) in &before.package {
                let known = scene.package.entry(id.clone());
                known.or_insert_with(|| package.clone());
            }
        }
        Marking::Signs => compare::picture::sign(resolved, &before.comparison),
    }
    Some(before.marking)
}

/// The boxes of a picture that hold others, and those that are only groupings.
struct Boxes {
    containers: Vec<String>,
    groups: Vec<String>,
}

impl Boxes {
    /// Finds them in a picture that has been grouped.
    fn of(graph: &Graph) -> Boxes {
        let (mut containers, mut groups) = (Vec::new(), Vec::new());
        graph.walk(&mut |node| {
            if !node.children.is_empty() {
                containers.push(node.id.clone());
            }
            if node.grouping {
                groups.push(node.id.clone());
            }
        });
        Boxes { containers, groups }
    }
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
