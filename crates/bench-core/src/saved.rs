//! Saved views (docs/QUERY-VIEWS.md §5): a view of a chosen part of a schema or model, kept
//! under a name.
//!
//! A saved view is a small file, `<name>.view.yaml`, in a `views/` folder: common's in the
//! project's own, a variant's in `variants/<V>/views/`, and a person's in
//! `changes/<person>/<V>/views/`. Of files of one name the nearest stands, as with a text
//! (`layers.rs`), so a saved view is shared and adopted with its variant.
//!
//! The file says what `view` is to be asked: what it is a view of, which things it keeps, the
//! view it opens in, and what the person had set. It is run on whatever version is on screen.
//! Gulliver does not read it.
//!
//! **It is checked.** A file that cannot be read, a view of something that is not there, a form
//! that names what nothing answers to, and a query Gulliver cannot run are each a problem with
//! the file ([`check`]), listed beside the model's own checks and the texts' links.

use crate::Error;
use crate::change;
use crate::commands::Desk;
use crate::kernel::Kernel;
use crate::layers::{self, Layered, Sort};
use crate::library::Target;
use crate::project::Project;
use crate::thing::Owner;
use crate::variant::{self, Variant};
use crate::views::{self, Selected, View};
use bench_view::Change;
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};
use serde_json::{Map, Value};
use std::path::{Path, PathBuf};
use ts_rs::TS;

/// The folder a variant's saved views are in, as common's are in the project's.
pub const VIEWS_FOLDER: &str = "views";

/// How the name of a saved view's file ends.
pub(crate) const VIEW_ENDING: &str = ".view.yaml";

/// The saved views, as files that go with a version.
const VIEWS: Sort = Sort {
    folder: VIEWS_FOLDER,
    ending: "view.yaml",
};

/// What `view` takes that a saved view does not keep under `set`: the first four have places of
/// their own in the file, and the rest are said each time the view is asked for.
const NOT_SET: [&str; 7] = [
    "target", "view", "select", "around", "variant", "against", "saved",
];

/// A saved view's file, as it is written.
#[derive(Debug, Clone, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
struct Written {
    /// What the view is called.
    title: String,
    /// What it is for, in a line.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    about: Option<String>,
    /// The schema or model it is a view of, as a command takes it.
    of: String,
    /// Which things it keeps, as `view` takes `select`. Everything, without it.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    select: Option<Value>,
    /// How many links out from what is kept to draw as well, faded.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    around: Option<Value>,
    /// Which of the catalogue's views it opens in.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    show: Option<String>,
    /// Whatever else `view` takes, as the person left it.
    #[serde(default, skip_serializing_if = "Map::is_empty")]
    set: Map<String, Value>,
    /// The words it was made from, when it was made by asking.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    prompt: Option<String>,
}

impl Written {
    /// Reads a saved view's file.
    fn read(file: &Path) -> Result<Written, String> {
        let text = std::fs::read_to_string(file).map_err(|problem| problem.to_string())?;
        serde_saphyr::from_str(&text).map_err(|problem| problem.to_string())
    }

    /// Takes apart what `view` was asked into what a saved view's file says.
    fn of(asked: &Value, title: &str, about: Option<&str>, prompt: Option<&str>) -> Written {
        let mut set = asked.as_object().cloned().unwrap_or_default();
        let mut taken = |key: &str| set.remove(key).filter(|value| !value.is_null());
        let text = |value: Value| value.as_str().map(str::to_string);
        let of = taken("target").and_then(text).unwrap_or_default();
        let show = taken("view").and_then(text);
        let (select, around) = (taken("select"), taken("around"));
        set.retain(|key, value| !NOT_SET.contains(&key.as_str()) && !value.is_null());
        Written {
            title: title.trim().to_string(),
            about: about.map(|about| about.trim().to_string()),
            of,
            select,
            around,
            show,
            set,
            prompt: prompt.map(|prompt| prompt.trim().to_string()),
        }
    }

    /// Returns what `view` is to be asked to show the saved view, but for the version.
    fn asking(&self) -> Value {
        let mut ask = self.set.clone();
        ask.retain(|key, _| !NOT_SET.contains(&key.as_str()));
        ask.insert("target".into(), self.of.clone().into());
        let kept = [
            ("view", self.show.clone().map(Value::from)),
            ("select", self.select.clone()),
            ("around", self.around.clone()),
        ];
        for (key, value) in kept {
            ask.extend(value.map(|value| (key.to_string(), value)));
        }
        Value::Object(ask)
    }

    /// Reads what the file asks of `view`, as `view` itself reads it, for one version.
    fn asked(&self, variant: &Variant) -> Result<views::Ask, String> {
        let mut ask = self.asking();
        ask["variant"] = variant.to_string().into();
        let read: Result<views::Ask, _> = serde_json::from_value(ask);
        let ask = read.map_err(|problem| format!("what it asks for cannot be read: {problem}"))?;
        if let Some(show) = &ask.view {
            View::named(ask.target.kind, show).map_err(|problem| problem.to_string())?;
        }
        Ok(ask)
    }

    /// Runs the view's selection on one version, and says how much it kept. Nothing, for a view
    /// of everything.
    fn run(&self, kernel: &mut Kernel, variant: &Variant) -> Result<Option<Selected>, String> {
        let ask = self.asked(variant)?;
        let there = kernel.parts(&ask.target).unwrap_or_default();
        if there.is_empty() {
            return Err(format!(
                "there is no {} named `{}` in this version",
                ask.target.kind, ask.target.id
            ));
        }
        let kept = ask.kept(kernel).map_err(|problem| problem.to_string())?;
        Ok(kept.map(|kept| kept.selected()))
    }

    /// Lists what is wrong with the view in one version.
    fn problems(&self, kernel: &mut Kernel, variant: &Variant) -> Vec<String> {
        match self.run(kernel, variant) {
            Ok(selected) => selected.map_or_else(Vec::new, |selected| selected.warnings),
            Err(why) => vec![why],
        }
    }
}

/// Something wrong with a saved view.
#[derive(Debug, Clone, Serialize, TS)]
#[ts(export_to = "answers.ts")]
pub struct ViewProblem {
    /// The saved view's name.
    pub view: String,
    /// Its file, as the project shows it.
    pub file: String,
    /// What is wrong, in a sentence.
    pub says: String,
}

/// One saved view of a version, as `saved-views` lists it.
#[derive(Debug, Clone, Serialize, TS)]
#[ts(export_to = "answers.ts")]
pub struct SavedView {
    /// Its name: what `view` takes as `saved`, and `remove-view` as `name`.
    pub name: String,
    /// What it is called.
    pub title: String,
    /// What it is for, when it says.
    pub about: Option<String>,
    /// Its file, as the project shows it.
    pub file: String,
    /// Whose the file is: common's, the shared variant's, or the person's own.
    pub whose: Owner,
    /// How it differs from common's view of that name: `added` or `changed`. Nothing when it is
    /// common's.
    pub change: Option<Change>,
    /// The schema or model it is a view of, as a command takes it. Nothing when the file cannot
    /// be read.
    pub of: Option<String>,
    /// What `view` is to be asked to show it: give it with the version. Nothing when the file
    /// cannot be read.
    #[ts(type = "unknown")]
    pub ask: Option<Value>,
    /// The words it was made from, when it was made by asking.
    pub prompt: Option<String>,
    /// What is wrong with it in this version: its file cannot be read, what it is a view of is
    /// not there, or its selection names what nothing answers to.
    pub problems: Vec<String>,
}

/// What `saved-views` answers.
#[derive(Debug, Clone, Serialize, TS)]
#[ts(export_to = "answers.ts")]
pub struct SavedViews {
    /// The version.
    pub variant: String,
    /// Its saved views, by name.
    pub views: Vec<SavedView>,
}

/// What `saved-views` takes.
#[derive(Debug, Clone, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct OfVariant {
    /// Which version: `common`, or a variant's name. Common if not said.
    #[serde(default)]
    pub variant: Variant,
}

/// What `save-view` takes.
#[derive(Debug, Clone, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct Save {
    /// The version the view is tried on, and the variant it is kept in. Asked of common, it goes
    /// into the person's own variant `draft`, and the answer says so.
    #[serde(default)]
    pub variant: Variant,
    /// What the view is called.
    pub title: String,
    /// Its name: small letters, digits and `-`. Without it, made from the title. A view of the
    /// person's own of that name is written over.
    pub name: Option<String>,
    /// What it is for, in a line.
    pub about: Option<String>,
    /// The words it was made from, when it was made by asking for it in words.
    pub prompt: Option<String>,
    /// The view to keep: what `view` takes, as it was asked. Its `target` is what the saved view
    /// is of; its `select`, `around`, `view` and whatever else was set are kept. Its `variant`
    /// and `against` are not: a saved view is of whatever version it is asked for.
    #[schemars(with = "views::Ask")]
    pub view: Value,
}

/// What `save-view` answers.
#[derive(Debug, Clone, Serialize, TS)]
#[ts(export_to = "answers.ts")]
pub struct KeptView {
    /// The variant the view went into: `draft`, when it was asked of common.
    pub variant: String,
    /// The view's name.
    pub name: String,
    /// The file that was written, as the project shows it.
    pub file: String,
    /// Whether a view of the person's own of that name was there, and was written over.
    pub replaced: bool,
    /// How much its selection keeps in the version it was tried on, with any warning. Nothing,
    /// for a view of everything.
    pub selected: Option<Selected>,
}

/// What `remove-view` takes.
#[derive(Debug, Clone, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct Remove {
    /// The variant the view is in.
    pub variant: Variant,
    /// The view's name. `saved-views` lists them.
    pub name: String,
}

/// What `remove-view` answers.
#[derive(Debug, Clone, Serialize, TS)]
#[ts(export_to = "answers.ts")]
pub struct Removed {
    /// The variant.
    pub variant: String,
    /// The view's name.
    pub name: String,
    /// The file that was taken away, as the project shows it.
    pub file: String,
    /// Whose view of that name stands now, when the shared variant or common has one.
    pub stands: Option<Owner>,
}

/// Lists the saved views of a version as one person reads it, by name.
fn files(project: &Project, person: &str, variant: &Variant) -> Vec<Layered> {
    VIEWS.files(&project.views, project, person, variant)
}

/// Lists the saved-view files of one `views/` folder, in name order.
pub(crate) fn in_folder(folder: &Path) -> Vec<PathBuf> {
    VIEWS.in_folder(folder)
}

/// Returns a number that changes whenever a saved view of the version is written, added or
/// removed.
pub(crate) fn fingerprint(project: &Project, person: &str, variant: &Variant) -> u64 {
    VIEWS.fingerprint(&project.views, project, person, variant)
}

/// Returns one saved view as `saved-views` lists it.
fn summary(project: &Project, kernel: &mut Kernel, variant: &Variant, file: &Layered) -> SavedView {
    let read = Written::read(&file.path);
    let problems = match &read {
        Ok(written) => written.problems(kernel, variant),
        Err(why) => vec![format!("the file cannot be read: {why}")],
    };
    let written = read.ok();
    let said = |of: fn(&Written) -> Option<String>| written.as_ref().and_then(of);
    SavedView {
        name: file.name.clone(),
        title: said(|written| Some(written.title.clone())).unwrap_or_else(|| file.name.clone()),
        about: said(|written| written.about.clone()),
        file: project.shown(&file.path),
        whose: file.whose,
        change: file.change(),
        of: said(|written| Some(written.of.clone())),
        ask: written.as_ref().map(Written::asking),
        prompt: said(|written| written.prompt.clone()),
        problems,
    }
}

/// Lists the saved views of a version, each with what is wrong with it there.
pub fn saved_views(
    project: &Project,
    kernel: &mut Kernel,
    person: &str,
    variant: &Variant,
) -> SavedViews {
    let files = files(project, person, variant);
    let views = files
        .iter()
        .map(|file| summary(project, kernel, variant, file));
    SavedViews {
        variant: variant.to_string(),
        views: views.collect(),
    }
}

/// Lists what is wrong with the saved views of a version.
pub fn check(
    project: &Project,
    kernel: &mut Kernel,
    person: &str,
    variant: &Variant,
) -> Vec<ViewProblem> {
    let views = saved_views(project, kernel, person, variant).views;
    let problems = |view: SavedView| {
        let problem = move |says: String| ViewProblem {
            view: view.name.clone(),
            file: view.file.clone(),
            says,
        };
        view.problems.clone().into_iter().map(problem)
    };
    views.into_iter().flat_map(problems).collect()
}

/// Returns what `view` is to be asked to show a saved view, but for the version.
///
/// # Errors
///
/// [`Error::NotFound`] when the version has no saved view of that name, and [`Error::Invalid`]
/// when its file cannot be read.
pub fn asking(
    project: &Project,
    person: &str,
    variant: &Variant,
    name: &str,
) -> Result<Value, Error> {
    let files = files(project, person, variant);
    let file = files.into_iter().find(|file| file.name == name);
    let file = file.ok_or_else(|| {
        Error::NotFound(format!(
            "there is no saved view named `{name}` in `{variant}`. `saved-views` lists them."
        ))
    })?;
    let written = Written::read(&file.path).map_err(|why| {
        Error::Invalid(format!(
            "{} cannot be read: {why}",
            project.shown(&file.path)
        ))
    })?;
    Ok(written.asking())
}

/// Reads what `view` is asked when it names a saved view: what the saved view asks, with
/// whatever else the call says standing in place of it. A call that names none is as it was.
///
/// # Errors
///
/// As [`asking`].
pub fn filled(project: &Project, person: &str, arguments: &Value) -> Result<Value, Error> {
    let Some(name) = arguments.get("saved").and_then(Value::as_str) else {
        return Ok(arguments.clone());
    };
    let variant = arguments.get("variant").cloned().unwrap_or_default();
    let variant: Variant = match variant {
        Value::Null => Variant::Common,
        said => serde_json::from_value(said).map_err(|why| Error::Invalid(why.to_string()))?,
    };
    let mut ask = asking(project, person, &variant, name)?;
    let said = arguments.as_object().into_iter().flatten();
    for (key, value) in said.filter(|(_, value)| !value.is_null()) {
        ask[key] = value.clone();
    }
    Ok(ask)
}

/// Keeps a view under a name, in the person's own changes to the variant. The selection is run
/// first, on the version the view was asked of.
///
/// # Errors
///
/// [`Error::Invalid`] when the view has no title, names no target, asks what `view` cannot
/// read or a selection that cannot be run, and when the name will not do; [`Error::NotFound`]
/// when there is no such variant or target; [`Error::Project`] when the file cannot be written.
pub fn save(desk: &mut Desk, person: &str, ask: &Save) -> Result<KeptView, Error> {
    if ask.title.trim().is_empty() {
        return Err(Error::Invalid(
            "a saved view has a title: what it is called in the list.".into(),
        ));
    }
    let (variant, folders) = variant::written_in(&desk.project, person, &ask.variant)?;
    let written = Written::of(
        &ask.view,
        &ask.title,
        ask.about.as_deref(),
        ask.prompt.as_deref(),
    );
    written.of.parse::<Target>()?;
    let name = match &ask.name {
        Some(name) => layers::named(name, "saved view")?.to_string(),
        None => layers::named(&layers::name_from(&written.title), "saved view")?.to_string(),
    };
    let (_, kernel) = desk.reading(person, &ask.variant)?;
    let selected = written
        .run(kernel, &ask.variant)
        .map_err(|why| Error::Invalid(format!("the view was not kept: {why}.")))?;

    variant::begin_mine(&folders, &variant)?;
    let folder = folders.mine.join(VIEWS_FOLDER);
    let file = folder.join(VIEWS.file_name(&name));
    let replaced = file.is_file();
    let text = change::yaml(&written)?;
    let done = std::fs::create_dir_all(&folder).and_then(|()| std::fs::write(&file, text));
    done.map_err(|problem| could_not(&file, "written", &problem))?;
    Ok(KeptView {
        file: desk.project.shown(&file),
        variant,
        name,
        replaced,
        selected,
    })
}

/// Says that a file could not be written or taken away.
fn could_not(file: &Path, done: &str, problem: &std::io::Error) -> Error {
    Error::Project(format!("{} could not be {done}: {problem}", file.display()))
}

/// Takes away a saved view of the person's own. One that is the shared variant's or common's is
/// not removed this way.
///
/// # Errors
///
/// [`Error::Invalid`] for common, and for a view that is not the person's own;
/// [`Error::NotFound`] when the variant has no saved view of that name; [`Error::Project`] when
/// the file cannot be taken away.
pub fn remove(project: &Project, person: &str, ask: &Remove) -> Result<Removed, Error> {
    let Variant::Named(variant) = &ask.variant else {
        return Err(Error::Invalid(
            "common's saved views are not removed by the bench: a view is removed from your own \
             changes to a variant."
                .into(),
        ));
    };
    let files = files(project, person, &ask.variant);
    let file = files.into_iter().find(|file| file.name == ask.name);
    let file = file.ok_or_else(|| {
        Error::NotFound(format!(
            "there is no saved view named `{}` in `{variant}`. `saved-views` lists them.",
            ask.name
        ))
    })?;
    if file.whose != Owner::Mine {
        return Err(Error::Invalid(format!(
            "`{}` is not a view of your own: its file is {}. Only a view in your own changes is \
             removed.",
            ask.name,
            project.shown(&file.path)
        )));
    }
    std::fs::remove_file(&file.path)
        .map_err(|problem| could_not(&file.path, "removed", &problem))?;
    // The folder is left when it holds anything else.
    let _ = file.path.parent().map(std::fs::remove_dir);
    let stands = files_named(project, person, &ask.variant, &ask.name);
    Ok(Removed {
        variant: variant.clone(),
        name: ask.name.clone(),
        file: project.shown(&file.path),
        stands,
    })
}

/// Returns whose saved view of a name stands in a version, when it has one.
fn files_named(project: &Project, person: &str, variant: &Variant, name: &str) -> Option<Owner> {
    let files = files(project, person, variant);
    files
        .into_iter()
        .find(|file| file.name == name)
        .map(|file| file.whose)
}
