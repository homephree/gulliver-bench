//! Changes (DESIGN.md §4.3). Each edit is one operation from a small closed list, written as the
//! next numbered file in the person's folder for the variant: a later part of the schema or model
//! it changes, in Gulliver's own YAML. The file's name says what it did, and its first comment says
//! who and when.
//!
//! The bench works out nothing "as if". It writes the file, Gulliver reads the variant again, and
//! what the variant then says is what Gulliver says.
//!
//! | on a model | on a schema |
//! |---|---|
//! | `add-element` | `add-class` |
//! | `set-property`, `take-value` | `add-property`, `allow` |
//! | `link`, `unlink` | `add-link-type`, `add-allowed-value` |
//! | `remove-element`, `put-back` | `describe` |

mod model;
mod schema;

use crate::commands::Desk;
use crate::kernel::{Kernel, Seen};
use crate::library::{Kind, Target};
use crate::project::Project;
use crate::texts::{self, TextProblem};
use crate::variant::{self, DRAFT, Folders, Variant};
use crate::{Error, check, compact};
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;
use std::path::{Path, PathBuf};
use ts_rs::TS;

/// What `change` takes: where the change is made, and the change.
#[derive(Debug, Clone, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct Ask {
    /// The schema or model to change, with its kind: `schema:@id` or `model:@id`.
    pub target: Target,
    /// The variant the change goes into. A change made while looking at common goes into the
    /// person's own variant `draft`, and the answer says so.
    #[serde(default)]
    pub variant: Variant,
    /// The change: `do` names the operation, and the rest is what that operation takes.
    pub change: Operation,
}

/// One edit. A model's elements and a schema's classes are named by id, by the last part of the
/// id, or by name.
#[derive(Debug, Clone, Deserialize, JsonSchema)]
#[serde(tag = "do", rename_all = "kebab-case", deny_unknown_fields)]
pub enum Operation {
    /// Model: adds an element.
    AddElement {
        /// The new element's id: letters, digits, `-` and `_`.
        id: String,
        /// The class it is of, as the model writes it: `Service`, or `label:Name`.
        class: String,
        /// Its properties: each name with its values.
        #[serde(default)]
        properties: BTreeMap<String, Vec<String>>,
    },
    /// Model: sets a property of an element to these values, in place of any it had.
    SetProperty {
        /// The element.
        id: String,
        /// The property's name.
        property: String,
        /// The values it is to have. At least one.
        values: Vec<String>,
    },
    /// Model: takes one value of a property away from an element, or every value.
    TakeValue {
        /// The element.
        id: String,
        /// The property's name.
        property: String,
        /// The value to take away. Without it, every value.
        value: Option<String>,
    },
    /// Model: links two elements.
    Link {
        /// The element the link leaves.
        source: String,
        /// The link's name: a property whose range is a class, or a link type.
        property: String,
        /// The element the link arrives at.
        target: String,
    },
    /// Model: takes a link between two elements away. Both elements stay.
    Unlink {
        /// The element the link leaves.
        source: String,
        /// The link's name.
        property: String,
        /// The element the link arrives at.
        target: String,
    },
    /// Model: removes an element, and the links to it.
    RemoveElement {
        /// The element.
        id: String,
    },
    /// Model: puts back an element that was removed, as it stood, with the links to it.
    PutBack {
        /// The element's id, as the model wrote it.
        id: String,
    },
    /// Schema: adds a class.
    AddClass {
        /// The new class's name.
        name: String,
        /// The package it sits in.
        package: Option<String>,
        /// The classes it is a kind of.
        #[serde(default)]
        extends: Vec<String>,
        /// What the class is for.
        description: Option<String>,
    },
    /// Schema: adds a property to a class.
    AddProperty {
        /// The class.
        class: String,
        /// The new property's name.
        name: String,
        /// What it holds: `string`, `integer`, `boolean`, `decimal`, `date`, `datetime`, a class
        /// or a list of allowed values.
        range: String,
        /// Whether every element of the class must have it.
        #[serde(default)]
        required: bool,
        /// Whether it may have more than one value.
        #[serde(default)]
        multivalued: bool,
        /// What the property is for.
        description: Option<String>,
    },
    /// Schema: sets what a property of a class allows, in place of what it allowed.
    Allow {
        /// The class.
        class: String,
        /// The property's name.
        property: String,
        /// What it holds, as for `add-property`.
        range: String,
        /// Whether every element of the class must have it.
        #[serde(default)]
        required: bool,
        /// Whether it may have more than one value.
        #[serde(default)]
        multivalued: bool,
    },
    /// Schema: adds a link type, a kind of link with a name of its own.
    AddLinkType {
        /// The new link type's name.
        name: String,
        /// The classes a link of this type may leave.
        source: Vec<String>,
        /// The classes it may arrive at.
        target: Vec<String>,
        /// What the link type is for.
        description: Option<String>,
    },
    /// Schema: adds a value to a list of allowed values.
    AddAllowedValue {
        /// The list's name.
        list: String,
        /// The new value.
        value: String,
    },
    /// Schema: says what a class or a link type is for.
    Describe {
        /// The class or link type.
        name: String,
        /// What it is for.
        description: String,
    },
}

impl Operation {
    /// Returns whether the operation changes a schema or a model.
    fn kind(&self) -> Kind {
        match self {
            Operation::AddElement { .. }
            | Operation::SetProperty { .. }
            | Operation::TakeValue { .. }
            | Operation::Link { .. }
            | Operation::Unlink { .. }
            | Operation::RemoveElement { .. }
            | Operation::PutBack { .. } => Kind::Model,
            Operation::AddClass { .. }
            | Operation::AddProperty { .. }
            | Operation::Allow { .. }
            | Operation::AddLinkType { .. }
            | Operation::AddAllowedValue { .. }
            | Operation::Describe { .. } => Kind::Schema,
        }
    }

    /// Returns the operation's name and the thing it is done to, which together name its file.
    fn named(&self) -> (&'static str, &str) {
        match self {
            Operation::AddElement { id, .. } => ("add-element", id),
            Operation::SetProperty { id, .. } => ("set-property", id),
            Operation::TakeValue { id, .. } => ("take-value", id),
            Operation::Link { source, .. } => ("link", source),
            Operation::Unlink { source, .. } => ("unlink", source),
            Operation::RemoveElement { id } => ("remove-element", id),
            Operation::PutBack { id } => ("put-back", id),
            Operation::AddClass { name, .. } => ("add-class", name),
            Operation::AddProperty { class, .. } => ("add-property", class),
            Operation::Allow { class, .. } => ("allow", class),
            Operation::AddLinkType { name, .. } => ("add-link-type", name),
            Operation::AddAllowedValue { list, .. } => ("add-allowed-value", list),
            Operation::Describe { name, .. } => ("describe", name),
        }
    }

    /// Returns the thing the operation brings into being, when it does: one it adds, or one it
    /// puts back.
    fn adds(&self) -> Option<&str> {
        match self {
            Operation::AddElement { id, .. } | Operation::PutBack { id } => Some(id),
            Operation::AddClass { name, .. } => Some(name),
            _ => None,
        }
    }

    /// Returns the element the operation removes, when it removes one.
    fn removes(&self) -> Option<&str> {
        match self {
            Operation::RemoveElement { id } => Some(id),
            _ => None,
        }
    }

    /// Says what the operation does, as a person would: the words of the file's first comment.
    fn says(&self) -> String {
        match self {
            Operation::AddElement { id, class, .. } => format!("adds the {class} `{id}`"),
            Operation::SetProperty {
                id,
                property,
                values,
            } => format!("sets `{property}` of `{id}` to {}", quoted(values)),
            Operation::TakeValue {
                id,
                property,
                value: Some(value),
            } => format!("takes \"{value}\" from `{property}` of `{id}`"),
            Operation::TakeValue { id, property, .. } => {
                format!("takes every value of `{property}` from `{id}`")
            }
            Operation::Link {
                source,
                property,
                target,
            } => format!("links `{source}` to `{target}` by `{property}`"),
            Operation::Unlink {
                source,
                property,
                target,
            } => format!("takes away the link `{property}` from `{source}` to `{target}`"),
            Operation::RemoveElement { id } => format!("removes `{id}`"),
            Operation::PutBack { id } => format!("puts `{id}` back"),
            Operation::AddClass { name, .. } => format!("adds the class `{name}`"),
            Operation::AddProperty { class, name, .. } => {
                format!("adds the property `{name}` to `{class}`")
            }
            Operation::Allow {
                class,
                property,
                range,
                ..
            } => format!("sets `{property}` of `{class}` to allow {range}"),
            Operation::AddLinkType { name, .. } => format!("adds the link type `{name}`"),
            Operation::AddAllowedValue { list, value } => {
                format!("adds \"{value}\" to the allowed values `{list}`")
            }
            Operation::Describe { name, .. } => format!("describes `{name}`"),
        }
    }
}

/// Writes values as a sentence lists them: each in quotes, with commas between.
fn quoted(values: &[String]) -> String {
    let each: Vec<String> = values.iter().map(|value| format!("\"{value}\"")).collect();
    each.join(", ")
}

/// What `change` answers.
#[derive(Debug, Clone, Serialize, TS)]
#[ts(export_to = "answers.ts")]
pub struct Changed {
    /// The variant the change went into.
    pub variant: String,
    /// Whether that is not the variant that was asked for: the person was looking at common, and
    /// the change went into their own variant `draft`.
    pub moved: bool,
    /// The file the change was written as, as the project shows it.
    pub file: String,
    /// What the change did, in words.
    pub what: String,
    /// The id, in full, of the thing the change added or put back, when it did: it is now there
    /// to select.
    pub added: Option<String>,
    /// The element the change removed, as the change named it, when it removed one: it is no
    /// longer there to select.
    pub removed: Option<String>,
    /// What Gulliver's check now finds wrong that it did not before this change.
    pub broke: Vec<check::Failure>,
    /// Everything the check now finds wrong.
    pub failures: Vec<check::Failure>,
}

/// One change of a variant, as `changes` lists it.
#[derive(Debug, Clone, Serialize, TS)]
#[ts(export_to = "answers.ts")]
pub struct ChangeSummary {
    /// The file, as the project shows it.
    pub file: String,
    /// Who made it, when the file says.
    pub who: Option<String>,
    /// When it was made, when the file says.
    pub when: Option<String>,
    /// What it did, in words. A file written by hand may not say, and its name is given.
    pub what: String,
    /// Whether it is one of the person's own changes, which they can undo, and not yet shared.
    pub mine: bool,
    /// What the check found wrong when this change was made, and still finds wrong.
    pub broke: Vec<String>,
}

/// What `changes` answers: a variant's changes, newest first, with what its check finds wrong.
#[derive(Debug, Clone, Serialize, TS)]
#[ts(export_to = "answers.ts")]
pub struct Changes {
    /// The variant.
    pub variant: String,
    /// Its changes, newest first: the person's own, then those already shared.
    pub changes: Vec<ChangeSummary>,
    /// Everything Gulliver's check finds wrong in what the variant changes.
    pub failures: Vec<check::Failure>,
    /// The file `undo` would take back: the person's last change, while it is a file of its
    /// own. Nothing when the person has made no change, or none since compacting.
    pub undo: Option<String>,
    /// Which of its files `compact` has something to do with: the person's own changes, the
    /// shared ones, both or neither.
    pub compact: Vec<compact::Of>,
    /// Whether `adopt` has anything to fold into common: the variant is shared.
    pub adopt: bool,
    /// What is wrong in the variant's texts: every link and picture that points at nothing.
    pub texts: Vec<TextProblem>,
}

/// What `undo` answers.
#[derive(Debug, Clone, Serialize, TS)]
#[ts(export_to = "answers.ts")]
pub struct Undone {
    /// The variant.
    pub variant: String,
    /// The file that was removed, as the project showed it.
    pub file: String,
    /// What that change had done, in words.
    pub what: String,
}

/// What `changes` and `undo` take.
#[derive(Debug, Clone, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct OfVariant {
    /// The variant, by name. `variants` lists them.
    pub variant: Variant,
}

/// The words that begin the comment line recording what a change broke.
const BROKE: &str = "# broke: ";

/// What stands between the names of the people who made the changes one file holds.
pub(crate) const AND: &str = " and ";

/// Makes the change a person asks for: writes it as the next file of their folder for the
/// variant, has Gulliver read the variant again, and checks it.
///
/// # Errors
///
/// [`Error::Invalid`] when the operation does not fit the target, names something that is not
/// there or not the target's own, or makes a file Gulliver cannot read (the file is then taken
/// away again); [`Error::NotFound`] when the variant or the target is not there; and
/// [`Error::Project`] when the file cannot be written.
pub fn change(desk: &mut Desk, person: &str, ask: &Ask) -> Result<Changed, Error> {
    let Ask {
        target,
        variant: asked,
        change: operation,
    } = ask;
    if operation.kind() != target.kind {
        let (name, _) = operation.named();
        return Err(Error::Invalid(format!(
            "`{name}` changes a {}, and `{target}` is a {}.",
            operation.kind(),
            target.kind
        )));
    }
    let name = match asked {
        Variant::Common => DRAFT.to_string(),
        Variant::Named(name) => name.clone(),
    };
    let variant = Variant::Named(name.clone());
    let folders = Folders::of(&desk.project, person, &name);
    let before = match (folders.exist(), asked) {
        (true, _) => variant.clone(),
        (false, Variant::Common) => Variant::Common,
        (false, Variant::Named(_)) => {
            return Err(Error::NotFound(format!(
                "there is no variant named `{name}`. `new-variant` makes one."
            )));
        }
    };

    let (project, kernel) = desk.reading(person, &before)?;
    let text = match target.kind {
        Kind::Model => model::part(project, kernel, target, operation)?,
        Kind::Schema => schema::part(kernel, target, operation)?,
    };
    let touched = check::touched(kernel, target)?;
    let failed_before = check::check(kernel, &touched)?;

    if !folders.mine.is_dir() {
        let says = if name == DRAFT {
            "Changes not yet given a name."
        } else {
            ""
        };
        variant::begin(&folders.mine, says)?;
    }
    let heading = format!("# {person}, {}: {}\n", now(), operation.says());
    let file = next_file(&folders.mine, operation, target.kind);
    write(&file, &format!("{heading}{text}"))?;

    let read_again = |desk: &mut Desk| -> Result<(Seen, Vec<check::Failure>), Error> {
        let (_, kernel) = desk.reading(person, &variant)?;
        let seen = kernel.view(target)?;
        Ok((seen, check::check(kernel, &touched)?))
    };
    let (seen, failures) = match read_again(desk) {
        Ok(read) => read,
        Err(problem) => {
            let _ = std::fs::remove_file(&file);
            return Err(Error::Invalid(format!(
                "the change was not made, because Gulliver could not read it:\n{problem}"
            )));
        }
    };
    let broke: Vec<check::Failure> = failures
        .iter()
        .filter(|failure| !failed_before.contains(failure))
        .cloned()
        .collect();
    if !broke.is_empty() {
        let recorded: String = broke
            .iter()
            .map(|failure| format!("{BROKE}{}\n", failure.message.replace('\n', " ")))
            .collect();
        write(&file, &format!("{heading}{recorded}{text}"))?;
    }
    Ok(Changed {
        variant: name,
        moved: asked == &Variant::Common,
        file: desk.project.shown(&file),
        what: operation.says(),
        added: operation.adds().and_then(|named| seen.id_of(named)),
        removed: operation.removes().map(str::to_string),
        broke,
        failures,
    })
}

/// Returns the time now on this machine, as a change's first comment writes it.
pub(crate) fn now() -> String {
    jiff::ZonedDateTime::now()
        .strftime("%Y-%m-%d %H:%M")
        .to_string()
}

/// Writes a file, saying which when it cannot be.
fn write(file: &Path, text: &str) -> Result<(), Error> {
    std::fs::write(file, text).map_err(|problem| {
        Error::Project(format!(
            "{} could not be written: {problem}",
            file.display()
        ))
    })
}

/// Returns the number a change file's name begins with.
pub(crate) fn number(file: &Path) -> Option<u32> {
    let name = file.file_name()?.to_str()?;
    name.split('-').next()?.parse().ok()
}

/// Returns the next change file of a folder: numbered after the last there, and named for what
/// the operation does and to what.
fn next_file(folder: &Path, operation: &Operation, kind: Kind) -> PathBuf {
    let last = variant::change_files(folder)
        .iter()
        .filter_map(|file| number(file))
        .max()
        .unwrap_or(0);
    let (does, to) = operation.named();
    let fit = |c: char| if c.is_ascii_alphanumeric() { c } else { '-' };
    let to: String = crate::kernel::short(to).chars().map(fit).take(40).collect();
    folder.join(format!("{:04}-{does}-{to}.{kind}.yaml", last + 1))
}

/// What the comments at the head of a change file say.
#[derive(Default)]
pub(crate) struct Heading {
    pub(crate) who: Option<String>,
    when: Option<String>,
    what: Option<String>,
    broke: Vec<String>,
}

impl Heading {
    /// Returns who made the changes the file holds: one person, or after compacting several.
    pub(crate) fn writers(&self) -> impl Iterator<Item = &str> {
        self.who.iter().flat_map(|who| who.split(AND))
    }

    /// Returns the lines that record what the file's changes broke, as the file writes them.
    pub(crate) fn broke(&self) -> String {
        let line = |broke: &String| format!("{BROKE}{broke}\n");
        self.broke.iter().map(line).collect()
    }

    /// Reads the comments at the head of a change file: `# who, when: what`, then a line for
    /// each thing the change broke. A file written by hand may have neither.
    pub(crate) fn read(file: &Path) -> Heading {
        let text = std::fs::read_to_string(file).unwrap_or_default();
        let mut comments = text.lines().take_while(|line| line.starts_with('#'));
        let mut heading = Heading::default();
        let first = comments.next().and_then(|line| line.strip_prefix("# "));
        if let Some((by, what)) = first.and_then(|line| line.split_once(": "))
            && let Some((who, when)) = by.split_once(", ")
        {
            heading.who = Some(who.to_string());
            heading.when = Some(when.to_string());
            heading.what = Some(what.to_string());
        }
        heading.broke = comments
            .filter_map(|line| line.strip_prefix(BROKE))
            .map(str::to_string)
            .collect();
        heading
    }
}

/// Describes one change file, with those of the failures it recorded that the check still finds.
fn summary(
    project: &Project,
    file: &Path,
    mine: bool,
    failing: &[check::Failure],
) -> ChangeSummary {
    let heading = Heading::read(file);
    let still = |message: &String| failing.iter().any(|failure| &failure.message == message);
    let name = file.file_name().and_then(|name| name.to_str());
    ChangeSummary {
        file: project.shown(file),
        who: heading.who,
        when: heading.when,
        what: heading
            .what
            .unwrap_or_else(|| name.unwrap_or_default().to_string()),
        mine,
        broke: heading.broke.into_iter().filter(still).collect(),
    }
}

/// Returns the schema or model a change file is a part of, read from its name and its `id:`.
pub(crate) fn target_of(file: &Path) -> Option<Target> {
    let name = file.file_name()?.to_str()?;
    let kind = if name.contains(".model.") {
        Kind::Model
    } else {
        Kind::Schema
    };
    let id = match kind {
        Kind::Model => crate::kernel::read_model(file).ok()?.id,
        Kind::Schema => crate::kernel::read_schema(file).ok()?.id,
    };
    Some(Target { kind, id })
}

/// Lists a variant's changes, newest first, with what its check finds wrong.
///
/// # Errors
///
/// [`Error::Invalid`] for common, which has no changes; [`Error::NotFound`] when there is no such
/// variant; and [`Error::Project`] when Gulliver cannot read it.
pub fn changes(desk: &mut Desk, person: &str, ask: &OfVariant) -> Result<Changes, Error> {
    let Variant::Named(name) = &ask.variant else {
        return Err(Error::Invalid(
            "common has no changes: it is what everyone works from. Name a variant.".into(),
        ));
    };
    let (project, kernel) = desk.reading(person, &ask.variant)?;
    let folders = Folders::of(project, person, name);
    let (mine, shared) = (
        variant::change_files(&folders.mine),
        variant::change_files(&folders.shared),
    );
    let mut touched: Vec<Target> = Vec::new();
    for target in mine
        .iter()
        .chain(&shared)
        .filter_map(|file| target_of(file))
    {
        for each in check::touched(kernel, &target)? {
            if !touched.contains(&each) {
                touched.push(each);
            }
        }
    }
    let failures = check::check(kernel, &touched)?;
    let texts = texts::check(project, kernel, person, &ask.variant)?;
    let newest_first = |files: &[PathBuf], mine: bool| -> Vec<ChangeSummary> {
        let described = files.iter().rev();
        described
            .map(|file| summary(project, file, mine, &failures))
            .collect()
    };
    let mut changes = newest_first(&mine, true);
    changes.extend(newest_first(&shared, false));
    let undo = last_of_mine(&folders, name).ok();
    Ok(Changes {
        variant: name.clone(),
        changes,
        failures,
        undo: undo.map(|file| project.shown(&file)),
        compact: compact::offered(&folders),
        adopt: folders.shared.is_dir(),
        texts,
    })
}

/// Returns the file `undo` takes back: the last of the person's own changes to a variant.
///
/// # Errors
///
/// [`Error::Invalid`] when the person has no change of their own there, and when the last is a
/// compacted file, which holds many changes.
fn last_of_mine(folders: &Folders, name: &str) -> Result<PathBuf, Error> {
    let Some(last) = variant::change_files(&folders.mine).pop() else {
        return Err(Error::Invalid(format!(
            "you have no change of your own in `{name}` to undo."
        )));
    };
    if compact::is_compacted(&last) {
        return Err(Error::Invalid(format!(
            "your changes in `{name}` have been compacted, so the last of them is no longer a \
             file of its own to take back. A change made since then can be undone."
        )));
    }
    Ok(last)
}

/// Undoes the person's last change to a variant: removes its file.
///
/// # Errors
///
/// [`Error::Invalid`] for common, and when the person has no change of their own in the variant
/// to undo; [`Error::Project`] when the file cannot be removed.
pub fn undo(project: &Project, person: &str, ask: &OfVariant) -> Result<Undone, Error> {
    let Variant::Named(name) = &ask.variant else {
        return Err(Error::Invalid(
            "common has no changes to undo. Name a variant.".into(),
        ));
    };
    let last = last_of_mine(&Folders::of(project, person, name), name)?;
    let undone = summary(project, &last, true, &[]);
    std::fs::remove_file(&last).map_err(|problem| {
        Error::Project(format!(
            "{} could not be removed: {problem}",
            last.display()
        ))
    })?;
    Ok(Undone {
        variant: name.clone(),
        file: undone.file,
        what: undone.what,
    })
}

/// Writes a part as the YAML Gulliver reads.
pub(crate) fn yaml<P: Serialize>(part: &P) -> Result<String, Error> {
    serde_saphyr::to_string(part).map_err(|problem| {
        Error::Internal(format!("a change could not be written as YAML: {problem}"))
    })
}

/// Reads every file of a target with `read`, in the order Gulliver reads them.
pub(crate) fn parts_of<P>(
    kernel: &mut Kernel,
    target: &Target,
    read: fn(&Path) -> Result<P, Error>,
) -> Result<Vec<P>, Error> {
    let files = kernel.parts(target)?;
    if files.is_empty() {
        return Err(Error::NotFound(format!(
            "there is no {} named `{}` on the library. `library` lists what is.",
            target.kind, target.id
        )));
    }
    files.iter().map(|file| read(file)).collect()
}

/// Gathers the entries every part gives for one list of its header, each once, in the order they
/// are first written.
pub(crate) fn gathered<'a>(lists: impl Iterator<Item = &'a Vec<String>>) -> Vec<String> {
    let mut all: Vec<String> = Vec::new();
    for entry in lists.flatten() {
        if !all.contains(entry) {
            all.push(entry.clone());
        }
    }
    all
}
