//! Documents (DESIGN.md §6.2, §6.3): Markdown that points at the model.
//!
//! A text is a Markdown file in a `texts/` folder: common's in the project's own, a variant's in
//! `variants/<V>/texts/`, and a person's in `changes/<person>/<V>/texts/`. A variant is read with
//! all three, a file nearer the person standing in place of one of the same name further off, as
//! its test files do. So a text is shared, compared and adopted with its variant.
//!
//! `new-text` starts one from a view: what was on screen, written as Markdown. From then on the
//! file is the person's: `write-text` writes what they give it and nothing else does.
//!
//! **Links are checked.** A link to a thing that is not in the variant, or a picture of a view
//! that cannot be drawn, is a problem with the file and the line ([`check`]), listed beside the
//! model's own checks. A thing lists the texts that mention it ([`mentions`]).

mod markdown;
pub mod written;

use crate::Error;
use crate::commands::Desk;
use crate::compact::fit;
use crate::kernel::{Kernel, short};
use crate::library::{Kind, Target};
use crate::project::Project;
use crate::thing::Owner;
use crate::variant::{self, Folders, Variant};
use crate::views::{self, Shown, View, Whole, in_full};
use bench_view::Change;
use markdown::{Found, Pointer, Read, Reference, Standing};
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::hash::{DefaultHasher, Hash, Hasher};
use std::path::{Path, PathBuf};
use ts_rs::TS;

/// The folder a variant's texts are in, as common's are in the project's.
pub const TEXTS_FOLDER: &str = "texts";
/// How a text's file name ends.
const ENDING: &str = "md";
/// The longest name a text may have.
const LONGEST_NAME: usize = 60;

/// One text of a variant, as its files lie.
#[derive(Debug, Clone)]
pub(crate) struct TextFile {
    /// Its name: the file's, without the ending.
    pub name: String,
    /// The file that is read: the person's own, else the shared variant's, else common's.
    pub path: PathBuf,
    /// Whose that file is.
    pub whose: Owner,
    /// Common's file of that name, when common has one.
    pub common: Option<PathBuf>,
}

impl TextFile {
    /// Says how the text differs from common's of that name: added, changed or not at all.
    fn change(&self) -> Option<Change> {
        let Some(common) = &self.common else {
            return Some(Change::Added);
        };
        let same =
            common == &self.path || std::fs::read(common).ok() == std::fs::read(&self.path).ok();
        (!same).then_some(Change::Changed)
    }
}

/// Lists the Markdown files of one `texts/` folder, in name order.
pub(crate) fn in_folder(folder: &Path) -> Vec<PathBuf> {
    let entries = std::fs::read_dir(folder).into_iter().flatten().flatten();
    let is_text =
        |path: &PathBuf| path.is_file() && path.extension().is_some_and(|ending| ending == ENDING);
    let mut files: Vec<PathBuf> = entries.map(|entry| entry.path()).filter(is_text).collect();
    files.sort();
    files
}

/// Returns a text's name: its file's, without the ending.
fn name_of(file: &Path) -> Option<String> {
    Some(file.file_stem()?.to_str()?.to_string())
}

/// Returns the `texts/` folders a version is read from, furthest from the person first, each
/// with whose it is.
fn folders(project: &Project, person: &str, variant: &Variant) -> Vec<(Owner, PathBuf)> {
    let mut read = vec![(Owner::Common, project.texts.clone())];
    if let Variant::Named(name) = variant {
        let of_variant = Folders::of(project, person, name);
        read.push((Owner::Variant, of_variant.shared.join(TEXTS_FOLDER)));
        read.push((Owner::Mine, of_variant.mine.join(TEXTS_FOLDER)));
    }
    read
}

/// Lists the texts of a version as one person reads it, by name.
pub(crate) fn files(project: &Project, person: &str, variant: &Variant) -> Vec<TextFile> {
    let mut texts: Vec<TextFile> = Vec::new();
    for (whose, folder) in folders(project, person, variant) {
        let named = |path: PathBuf| Some((name_of(&path)?, path));
        for (name, path) in in_folder(&folder).into_iter().filter_map(named) {
            let common = (whose == Owner::Common).then(|| path.clone());
            match texts.iter_mut().find(|text| text.name == name) {
                Some(text) => (text.path, text.whose) = (path, whose),
                None => texts.push(TextFile {
                    name,
                    path,
                    whose,
                    common,
                }),
            }
        }
    }
    texts.sort_by(|a, b| a.name.cmp(&b.name));
    texts
}

/// Returns a number that changes whenever a text of the version is written, added or removed.
pub(crate) fn fingerprint(project: &Project, person: &str, variant: &Variant) -> u64 {
    let mut hasher = DefaultHasher::new();
    for text in files(project, person, variant) {
        let written = std::fs::metadata(&text.path)
            .and_then(|file| file.modified())
            .ok();
        (text.path, written).hash(&mut hasher);
    }
    hasher.finish()
}

/// Something wrong in a text: a link or a picture that points at nothing.
#[derive(Debug, Clone, Serialize, TS)]
#[ts(export_to = "answers.ts")]
pub struct TextProblem {
    /// The text's name.
    pub text: String,
    /// Its file, as the project shows it.
    pub file: String,
    /// The line of the file, counted from one.
    pub line: usize,
    /// What is wrong, in a sentence.
    pub says: String,
}

/// One text of a version, as `texts` lists it.
#[derive(Debug, Clone, Serialize, TS)]
#[ts(export_to = "answers.ts")]
pub struct TextSummary {
    /// Its name: what `read-text` and `write-text` take.
    pub name: String,
    /// What it is called.
    pub title: String,
    /// Its file, as the project shows it.
    pub file: String,
    /// Whose the file is: common's, the shared variant's, or the person's own.
    pub whose: Owner,
    /// How it differs from common's text of that name: `added` or `changed`. Nothing when it
    /// is common's.
    pub change: Option<Change>,
    /// How many of its links and pictures point at nothing.
    pub problems: usize,
}

/// What `texts` answers.
#[derive(Debug, Clone, Serialize, TS)]
#[ts(export_to = "answers.ts")]
pub struct Texts {
    /// The version.
    pub variant: String,
    /// Its texts, by name.
    pub texts: Vec<TextSummary>,
}

/// What `read-text` and `write-text` answer: one text, as it is written and as it is shown.
#[derive(Debug, Clone, Serialize, TS)]
#[ts(export_to = "answers.ts")]
pub struct Document {
    /// The version it was read in.
    pub variant: String,
    /// Its name.
    pub name: String,
    /// What it is called: its front matter's `title`, or its name.
    pub title: String,
    /// Its file, as the project shows it.
    pub file: String,
    /// Whose the file is.
    pub whose: Owner,
    /// How it differs from common's text of that name.
    pub change: Option<Change>,
    /// What it was made from, as its front matter says: `text of @corner-clinic`.
    pub made_from: Option<String>,
    /// The file's text, as it is written: what `write-text` takes back.
    pub markdown: String,
    /// The text as HTML. A link to a thing is `<a class="thing" data-thing=ID data-target=TARGET>`;
    /// a picture is `<span class="view" data-ask=JSON>`, where the JSON is what `view` is to be
    /// asked. What points at nothing has the class `missing`.
    pub html: String,
    /// Every link and picture that points at nothing.
    pub problems: Vec<TextProblem>,
}

/// One place a text mentions a thing.
#[derive(Debug, Clone, Serialize, TS)]
#[ts(export_to = "answers.ts")]
pub struct Mention {
    /// The text's name.
    pub text: String,
    /// What the text is called.
    pub title: String,
    /// The line of its file, counted from one.
    pub line: usize,
}

/// What `texts` takes.
#[derive(Debug, Clone, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct OfVariant {
    /// Which version: `common`, or a variant's name. Common if not said.
    #[serde(default)]
    pub variant: Variant,
}

/// What `read-text` takes.
#[derive(Debug, Clone, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct OfText {
    /// Which version: `common`, or a variant's name. Common if not said.
    #[serde(default)]
    pub variant: Variant,
    /// The text's name. `texts` lists them.
    pub name: String,
}

/// What `new-text` takes.
#[derive(Debug, Clone, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct New {
    /// The schema or model the text is of: `schema:@id` or `model:@id`.
    pub target: Target,
    /// The version it is read in, and the variant the text goes into. Asked of common, the text
    /// goes into the person's own variant `draft`, and the answer says so.
    #[serde(default)]
    pub variant: Variant,
    /// The view to start from, as `views` names them: one that is words, whose words become
    /// the text, or a picture, which the text then shows. Without one, the text.
    pub view: Option<String>,
    /// The thing the view starts from, for a view that starts from one.
    pub focus: Option<String>,
    /// What the text is called. Without it, what the view is called.
    pub title: Option<String>,
    /// The text's name: small letters, digits and `-`. Without it, made from the title.
    pub name: Option<String>,
}

/// What `write-text` takes.
#[derive(Debug, Clone, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct Write {
    /// The variant the text is in. Asked of common, it is written into the person's own variant
    /// `draft`.
    #[serde(default)]
    pub variant: Variant,
    /// The text's name: small letters, digits and `-`.
    pub name: String,
    /// The whole of the file: its front matter, between lines of `---`, and its Markdown.
    pub markdown: String,
}

/// What `new-text` answers.
#[derive(Debug, Clone, Serialize, TS)]
#[ts(export_to = "answers.ts")]
pub struct Begun {
    /// The variant the text went into: `draft`, when it was asked of common.
    pub variant: String,
    /// The text's name.
    pub name: String,
    /// The file that was written, as the project shows it.
    pub file: String,
}

/// The library as a text's links are looked up in it: every schema and model of one version,
/// each read when a text first points at it.
struct Finder<'a> {
    kernel: &'a mut Kernel,
    /// The version, as `view` is asked for it.
    variant: &'a Variant,
    /// Every schema and model there is.
    targets: Vec<Target>,
    /// Those read so far. One Gulliver could not read is kept as nothing.
    read: HashMap<Target, Option<Whole>>,
}

impl<'a> Finder<'a> {
    /// Returns a finder for one version of the library.
    fn of(kernel: &'a mut Kernel, variant: &'a Variant) -> Result<Finder<'a>, Error> {
        let listed = kernel.listing()?.entries.into_iter();
        Ok(Finder {
            targets: listed.map(|entry| entry.target).collect(),
            kernel,
            variant,
            read: HashMap::new(),
        })
    }

    /// Finds the schema or model an id names: the model, where a model and a schema share it.
    fn target(&self, id: &str) -> Result<Target, String> {
        let of_kind = |kind: Kind| {
            let is_it = |target: &&Target| target.kind == kind && target.id == id;
            self.targets.iter().find(is_it).cloned()
        };
        let found = of_kind(Kind::Model).or_else(|| of_kind(Kind::Schema));
        found.ok_or_else(|| format!("there is no schema or model `{id}` in this version"))
    }

    /// Finds a thing of a schema or model by the last part of its id.
    fn thing(&mut self, target: &Target, said: &str) -> Result<String, String> {
        let kernel = &mut *self.kernel;
        let read = self.read.entry(target.clone());
        let whole = read.or_insert_with(|| in_full(kernel, target).ok());
        let things = whole.iter().flat_map(|whole| whole.graph.things());
        let found = things.into_iter().find(|node| short(&node.id) == said);
        let missing = || format!("`{said}` is not in `{}` in this version", target.id);
        found.map(|node| node.id.clone()).ok_or_else(missing)
    }

    /// Finds the view a picture names, and what `view` is to be asked to draw it.
    fn picture(
        &mut self,
        target: &Target,
        name: &str,
        focus: Option<&str>,
    ) -> Result<serde_json::Value, String> {
        let view = View::named(target.kind, name).map_err(|problem| problem.to_string())?;
        let mut ask = serde_json::json!({
            "target": target.to_string(),
            "variant": self.variant.to_string(),
            "view": view.name,
        });
        match (view.focus, focus) {
            (true, None) => {
                return Err(format!(
                    "the view `{name}` starts from one thing: name it after `#`, as in \
                     `view:{name}@{}#its-id`",
                    target.id
                ));
            }
            (_, Some(focus)) => ask["focus"] = self.thing(target, focus)?.into(),
            (false, None) => {}
        }
        Ok(ask)
    }

    /// Finds what one pointer of a text points at. `made_from` is the schema or model the text
    /// says it was made from, which a picture that names none is of.
    fn find(&mut self, pointer: &Pointer, made_from: Option<&str>) -> Found {
        let found = match (&pointer.reference, pointer.standing) {
            (Reference::Web, Standing::Link) => Ok(Found::Web),
            (Reference::Thing { target, thing }, Standing::Link) => {
                self.target(target).and_then(|target| {
                    let id = match thing {
                        Some(thing) => self.thing(&target, thing)?,
                        None => String::new(),
                    };
                    Ok(Found::Thing {
                        id,
                        target: target.to_string(),
                    })
                })
            }
            (
                Reference::Picture {
                    view,
                    target,
                    focus,
                },
                Standing::Picture,
            ) => {
                let of = target.as_deref().or(made_from).ok_or_else(|| {
                    format!(
                        "the text does not say which schema or model `{view}` is a view of: \
                         write `view:{view}@its-id`"
                    )
                });
                let target = of.and_then(|id| self.target(id));
                let ask = target.and_then(|target| self.picture(&target, view, focus.as_deref()));
                ask.map(Found::Picture)
            }
            (_, Standing::Picture) => {
                Err("a picture in a text is a view: write `view:` and the view's name".to_string())
            }
            (_, Standing::Link) => Err("only a web address is followed out of a text".to_string()),
        };
        found.unwrap_or_else(Found::Missing)
    }
}

/// One text read from its file, with what each of its pointers was found to point at.
struct Looked {
    file: TextFile,
    text: String,
    read: Read,
    found: Vec<Found>,
}

impl Looked {
    /// Reads a text's file and looks up everything it points at.
    fn at(file: TextFile, finder: &mut Finder) -> Result<Looked, Error> {
        let text = std::fs::read_to_string(&file.path).map_err(|problem| {
            Error::Project(format!(
                "{} could not be read: {problem}",
                file.path.display()
            ))
        })?;
        let read = markdown::read(&text);
        let made_from = read.front.made_from();
        let found = read
            .pointers
            .iter()
            .map(|pointer| finder.find(pointer, made_from));
        Ok(Looked {
            found: found.collect(),
            file,
            text,
            read,
        })
    }

    /// Returns what the text is called: its front matter's title, or its name.
    fn title(&self) -> String {
        let title = self
            .read
            .front
            .title
            .clone()
            .filter(|title| !title.trim().is_empty());
        title.unwrap_or_else(|| self.file.name.clone())
    }

    /// Lists what is wrong in the text: front matter that cannot be read, and every link and
    /// picture that points at nothing.
    fn problems(&self, project: &Project) -> Vec<TextProblem> {
        let problem = |line: usize, says: String| TextProblem {
            text: self.file.name.clone(),
            file: project.shown(&self.file.path),
            line,
            says,
        };
        let front = self.read.unreadable.iter().map(|why| {
            problem(
                1,
                format!("what the text says of itself, above its text, cannot be read: {why}"),
            )
        });
        let pointed = self.read.pointers.iter().zip(&self.found);
        let missing = pointed.filter_map(|(pointer, found)| match found {
            Found::Missing(why) => Some(problem(
                pointer.line,
                format!("`{}`: {why}.", pointer.written),
            )),
            _ => None,
        });
        front.chain(missing).collect()
    }

    /// Returns the lines on which the text links to a thing.
    fn lines_to(&self, thing: &str) -> impl Iterator<Item = usize> {
        let pointed = self.read.pointers.iter().zip(&self.found);
        pointed.filter_map(move |(pointer, found)| match found {
            Found::Thing { id, .. } if id == thing => Some(pointer.line),
            _ => None,
        })
    }

    /// Returns the text as `texts` lists it.
    fn summary(&self, project: &Project) -> TextSummary {
        TextSummary {
            name: self.file.name.clone(),
            title: self.title(),
            file: project.shown(&self.file.path),
            whose: self.file.whose,
            change: self.file.change(),
            problems: self.problems(project).len(),
        }
    }

    /// Returns the text as `read-text` answers it.
    fn document(&self, project: &Project, variant: &Variant) -> Document {
        let mut found = self.found.iter().cloned();
        let missing = || Found::Missing("nothing is pointed at".to_string());
        let html = markdown::html(&self.text, &self.read, |_| {
            found.next().unwrap_or_else(missing)
        });
        Document {
            variant: variant.to_string(),
            name: self.file.name.clone(),
            title: self.title(),
            file: project.shown(&self.file.path),
            whose: self.file.whose,
            change: self.file.change(),
            made_from: self.read.front.view.clone(),
            markdown: self.text.clone(),
            html,
            problems: self.problems(project),
        }
    }
}

/// Reads every text of a version, with what each points at.
fn looked(
    project: &Project,
    kernel: &mut Kernel,
    person: &str,
    variant: &Variant,
) -> Result<Vec<Looked>, Error> {
    let files = files(project, person, variant);
    if files.is_empty() {
        return Ok(Vec::new());
    }
    let mut finder = Finder::of(kernel, variant)?;
    let read = files.into_iter().map(|file| Looked::at(file, &mut finder));
    read.collect()
}

/// Lists the texts of a version.
///
/// # Errors
///
/// [`Error::Project`] when a text's file or the library cannot be read.
pub fn texts(
    project: &Project,
    kernel: &mut Kernel,
    person: &str,
    variant: &Variant,
) -> Result<Texts, Error> {
    let texts = looked(project, kernel, person, variant)?;
    Ok(Texts {
        variant: variant.to_string(),
        texts: texts.iter().map(|text| text.summary(project)).collect(),
    })
}

/// Lists what is wrong in the texts of a version: every link and picture that points at nothing.
///
/// # Errors
///
/// As [`texts`].
pub fn check(
    project: &Project,
    kernel: &mut Kernel,
    person: &str,
    variant: &Variant,
) -> Result<Vec<TextProblem>, Error> {
    let texts = looked(project, kernel, person, variant)?;
    Ok(texts
        .iter()
        .flat_map(|text| text.problems(project))
        .collect())
}

/// Lists the places the texts of a version link to one thing.
///
/// # Errors
///
/// As [`texts`].
pub fn mentions(
    project: &Project,
    kernel: &mut Kernel,
    person: &str,
    variant: &Variant,
    thing: &str,
) -> Result<Vec<Mention>, Error> {
    let texts = looked(project, kernel, person, variant)?;
    let mention = |text: &Looked, line: usize| Mention {
        text: text.file.name.clone(),
        title: text.title(),
        line,
    };
    let of_text = |text: &Looked| {
        let lines: Vec<usize> = text.lines_to(thing).collect();
        lines
            .into_iter()
            .map(|line| mention(text, line))
            .collect::<Vec<Mention>>()
    };
    Ok(texts.iter().flat_map(of_text).collect())
}

/// Reads one text of a version.
///
/// # Errors
///
/// [`Error::NotFound`] when the version has no text of that name, and as [`texts`].
pub fn read(
    project: &Project,
    kernel: &mut Kernel,
    person: &str,
    ask: &OfText,
) -> Result<Document, Error> {
    let files = files(project, person, &ask.variant);
    let file = files.into_iter().find(|file| file.name == ask.name);
    let file = file.ok_or_else(|| {
        Error::NotFound(format!(
            "there is no text named `{}` in `{}`. `texts` lists them.",
            ask.name, ask.variant
        ))
    })?;
    let mut finder = Finder::of(kernel, &ask.variant)?;
    let looked = Looked::at(file, &mut finder)?;
    Ok(looked.document(project, &ask.variant))
}

/// Checks that a name will do for a text: small letters, digits and `-`, and not too long.
fn named(said: &str) -> Result<&str, Error> {
    let fits = |c: char| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '-';
    let will_do = !said.is_empty() && said.len() <= LONGEST_NAME && said.chars().all(fits);
    will_do.then_some(said).ok_or_else(|| {
        Error::Invalid(format!(
            "`{said}` will not do as a text's name. Use small letters, digits and `-`, at most \
             {LONGEST_NAME} of them."
        ))
    })
}

/// Makes a name for a text from what it is called.
fn name_from(title: &str) -> String {
    let fitted = fit(title);
    let words = fitted.split('-').filter(|word| !word.is_empty());
    let name = words.collect::<Vec<&str>>().join("-");
    name.chars().take(LONGEST_NAME).collect()
}

/// Writes a text's file among a person's own changes to a variant, beginning the variant's
/// folder if it is not there.
fn write_mine(folders: &Folders, variant: &str, name: &str, text: &str) -> Result<PathBuf, Error> {
    variant::begin_mine(folders, variant)?;
    let folder = folders.mine.join(TEXTS_FOLDER);
    let file = folder.join(format!("{name}.{ENDING}"));
    let written = std::fs::create_dir_all(&folder).and_then(|()| std::fs::write(&file, text));
    written.map_err(|problem| {
        Error::Project(format!(
            "{} could not be written: {problem}",
            file.display()
        ))
    })?;
    Ok(file)
}

/// Returns what a view is called, and the Markdown a text made from it begins as: the words of
/// a view that is words, and a picture of a view that is one.
fn begun_from(target: &Target, shown: &Shown) -> Result<(String, String), Error> {
    match shown {
        Shown::Words(text) => Ok((text.title.clone(), written::markdown(target, text))),
        Shown::Picture(picture) => {
            let body = format!("![{}]({}{})\n", picture.title, "view:", picture.view);
            Ok((picture.title.clone(), body))
        }
        Shown::Grid(_) | Shown::Tables(_) => Err(Error::Invalid(
            "a text is started from a view that is words or a picture. `views` says which each is."
                .to_string(),
        )),
    }
}

/// Starts a text from a view: what the view says or shows, written as Markdown in the person's
/// own changes to the variant.
///
/// # Errors
///
/// [`Error::Invalid`] when the view is a grid or tables, when the name will not do, and when the
/// variant already has a text of that name; [`Error::NotFound`] when there is no such variant,
/// target or view; [`Error::Project`] when the file cannot be written.
pub fn new(desk: &mut Desk, person: &str, ask: &New) -> Result<Begun, Error> {
    let (variant, folders) = variant::written_in(&desk.project, person, &ask.variant)?;
    let (project, kernel) = desk.reading(person, &ask.variant)?;
    let view = views::Ask::of(
        &ask.target,
        &ask.variant,
        ask.view.as_deref(),
        ask.focus.as_deref(),
    );
    let shown = views::view(project, kernel, &view, None)?;
    let (shown_title, body) = begun_from(&ask.target, &shown)?;
    let title = ask.title.clone().unwrap_or(shown_title);
    let name = match &ask.name {
        Some(name) => named(name)?.to_string(),
        None => named(&name_from(&title))?.to_string(),
    };
    let taken = |text: &TextFile| text.name == name;
    let there = files(project, person, &Variant::Named(variant.clone()));
    if there.iter().any(taken) || files(project, person, &ask.variant).iter().any(taken) {
        return Err(Error::Invalid(format!(
            "`{variant}` already has a text named `{name}`, and the bench does not write over a \
             text. Give this one another name."
        )));
    }
    let made_from = format!("{} of @{}", shown.view(), ask.target.id);
    let front = serde_json::json!({ "title": title, "view": made_from });
    let front = crate::change::yaml(&front)?;
    let file = write_mine(
        &folders,
        &variant,
        &name,
        &format!("---\n{front}---\n\n{body}"),
    )?;
    Ok(Begun {
        file: desk.project.shown(&file),
        variant,
        name,
    })
}

/// Writes a text of the person's own: the whole file, as given. A text that was common's or
/// the shared variant's becomes a file of the person's own that stands in its place.
///
/// # Errors
///
/// [`Error::Invalid`] when the name will not do; [`Error::NotFound`] when there is no such
/// variant; [`Error::Project`] when the file cannot be written or the library cannot be read.
pub fn write(desk: &mut Desk, person: &str, ask: &Write) -> Result<Document, Error> {
    let name = named(&ask.name)?.to_string();
    let (variant, folders) = variant::written_in(&desk.project, person, &ask.variant)?;
    write_mine(&folders, &variant, &name, &ask.markdown)?;
    let variant = Variant::Named(variant);
    let (project, kernel) = desk.reading(person, &variant)?;
    read(
        project,
        kernel,
        person,
        &OfText {
            variant: variant.clone(),
            name,
        },
    )
}
