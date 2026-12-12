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

pub mod ids;
mod model;
mod schema;

pub use model::ModelOperation;
pub use schema::SchemaOperation;

use crate::commands::Desk;
use crate::kernel::{Kernel, Seen};
use crate::library::{Kind, Target};
use crate::project::Project;
use crate::saved::{self, ViewProblem};
use crate::texts::{self, TextProblem};
use crate::variant::{self, DRAFT, Folders, Variant};
use crate::{Error, check, compact};
use schemars::JsonSchema;
use serde::de::Error as _;
use serde::{Deserialize, Deserializer, Serialize};
use serde_json::Value;
use std::path::{Path, PathBuf};
use strum::VariantNames;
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

/// One edit, of a model or of a schema: `do` names the operation, and says which.
#[derive(Debug, Clone, JsonSchema)]
#[schemars(untagged)]
pub enum Operation {
    /// An edit of a model.
    Model(ModelOperation),
    /// An edit of a schema.
    Schema(SchemaOperation),
}

impl<'de> Deserialize<'de> for Operation {
    /// Reads an operation by its name, `do`: a model's or a schema's, whichever has one of that
    /// name. What is wrong with the rest is then said of that operation, and not of all of them.
    fn deserialize<D: Deserializer<'de>>(written: D) -> Result<Self, D::Error> {
        let written = Value::deserialize(written)?;
        let name = written.get("do").and_then(Value::as_str);
        let name = name.ok_or_else(|| D::Error::missing_field("do"))?;
        let read = if ModelOperation::VARIANTS.contains(&name) {
            ModelOperation::deserialize(written).map(Operation::Model)
        } else if SchemaOperation::VARIANTS.contains(&name) {
            SchemaOperation::deserialize(written).map(Operation::Schema)
        } else {
            let all = [ModelOperation::VARIANTS, SchemaOperation::VARIANTS].concat();
            let all = all.join("`, `");
            // As serde says it of an enum, which this was before it was two.
            return Err(D::Error::custom(format!(
                "unknown variant `{name}`, expected one of `{all}`"
            )));
        };
        read.map_err(D::Error::custom)
    }
}

impl Operation {
    /// Returns whether the operation changes a schema or a model.
    fn kind(&self) -> Kind {
        match self {
            Operation::Model(_) => Kind::Model,
            Operation::Schema(_) => Kind::Schema,
        }
    }

    /// Holds the operation to the kind of thing it is asked of.
    fn fits(&self, target: &Target) -> Result<(), Error> {
        if target.is_all_models() {
            return Err(Error::Invalid(format!(
                "`{target}` is every model together: it is looked at and asked of, and not \
                 changed. Make the change to the model the thing belongs in."
            )));
        }
        if self.kind() == target.kind {
            return Ok(());
        }
        Err(Error::Invalid(format!(
            "`{}` changes a {}, and `{target}` is a {}.",
            self.name(),
            self.kind(),
            target.kind
        )))
    }

    /// Returns the operation's name, as `do` says it.
    fn name(&self) -> &'static str {
        match self {
            Operation::Model(operation) => operation.into(),
            Operation::Schema(operation) => operation.into(),
        }
    }

    /// Returns the thing the operation is done to. With the operation's name it names the file.
    fn subject(&self) -> &str {
        match self {
            Operation::Model(operation) => operation.subject(),
            Operation::Schema(operation) => operation.subject(),
        }
    }

    /// Returns the thing the operation brings into being, when it does: one it adds, or one it
    /// puts back.
    fn adds(&self) -> Option<&str> {
        match self {
            Operation::Model(operation) => operation.adds(),
            Operation::Schema(operation) => operation.adds(),
        }
    }

    /// Returns the line that records an id an element had before the operation, when it gave
    /// the element another: what a comparison reads to show one element and not two.
    fn was(&self) -> String {
        let renames = match self {
            Operation::Model(operation) => operation.renames(),
            Operation::Schema(_) => None,
        };
        let line = |(new, old): (&str, &str)| format!("{WAS}{new} {old}\n");
        renames.map(line).unwrap_or_default()
    }

    /// Returns the id the operation gives an element that the model has not had: a new
    /// element's, or the one an element is renamed to.
    fn new_id(&self) -> Option<&str> {
        match self {
            Operation::Model(operation) => operation.new_id(),
            Operation::Schema(_) => None,
        }
    }

    /// Returns the element the operation removes, when it removes one.
    fn removes(&self) -> Option<&str> {
        match self {
            Operation::Model(operation) => operation.removes(),
            Operation::Schema(_) => None,
        }
    }

    /// Says what the operation does, as a person would: the words of the file's first comment.
    fn says(&self) -> String {
        match self {
            Operation::Model(operation) => operation.says(),
            Operation::Schema(operation) => operation.says(),
        }
    }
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
    /// The other variants the person can read that have an element of the id this change gave a
    /// new one. Adopting both would make the two one element: `rename` gives this one another id.
    pub elsewhere: Vec<String>,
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
    /// What is wrong with the variant's saved views.
    pub views: Vec<ViewProblem>,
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

/// The words that begin the comment line recording that an element had another id: the id it has
/// now, then the id it had.
const WAS: &str = "# was: ";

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
    operation.fits(target)?;
    let place = Place::of(&desk.project, person, asked)?;

    let (project, kernel) = desk.reading(person, &place.read_first)?;
    let text = match operation {
        Operation::Model(operation) => model::part(project, kernel, target, operation)?,
        Operation::Schema(operation) => schema::part(kernel, target, operation)?,
    };
    let touched = check::touched(kernel, target)?;
    let failed_before = check::check(kernel, &touched)?;

    place.begin()?;
    let heading = format!(
        "# {person}, {}: {}\n{}",
        now(),
        operation.says(),
        operation.was()
    );
    let file = next_file(&place.folders.mine, operation, target.kind);
    write(&file, &format!("{heading}{text}"))?;

    let variant = Variant::Named(place.name.clone());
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
    let broke = new_among(&failures, &failed_before);
    if !broke.is_empty() {
        write(&file, &format!("{heading}{}{text}", recorded(&broke)))?;
    }
    let elsewhere = operation.new_id().map(|id| {
        let variant = Variant::Named(place.name.clone());
        ids::Elsewhere::read(&desk.project, person, target, &variant).with(id)
    });
    Ok(Changed {
        elsewhere: elsewhere.unwrap_or_default(),
        variant: place.name,
        moved: asked == &Variant::Common,
        file: desk.project.shown(&file),
        what: operation.says(),
        added: operation.adds().and_then(|named| seen.id_of(named)),
        removed: operation.removes().map(str::to_string),
        broke,
        failures,
    })
}

/// Where a change goes: the person's folder for a variant, which a first change begins.
struct Place {
    /// The variant's name: the one asked for, or `draft` for a change made looking at common.
    name: String,
    folders: Folders,
    /// The version the change is worked out against: the variant, or common where the variant is
    /// only now begun.
    read_first: Variant,
}

impl Place {
    /// Finds where a change asked of a version goes. One asked of common goes into `draft`.
    fn of(project: &Project, person: &str, asked: &Variant) -> Result<Place, Error> {
        let name = match asked {
            Variant::Common => DRAFT.to_string(),
            Variant::Named(name) => name.clone(),
        };
        let folders = Folders::of(project, person, &name);
        let read_first = match (folders.exist(), asked) {
            (true, _) => Variant::Named(name.clone()),
            (false, Variant::Common) => Variant::Common,
            (false, Variant::Named(_)) => {
                return Err(Error::NotFound(format!(
                    "there is no variant named `{name}`. `new-variant` makes one."
                )));
            }
        };
        Ok(Place {
            name,
            folders,
            read_first,
        })
    }

    /// Makes the person's folder for the variant, if this is their first change to it.
    fn begin(&self) -> Result<(), Error> {
        if self.folders.mine.is_dir() {
            return Ok(());
        }
        let says = if self.name == DRAFT {
            "Changes not yet given a name."
        } else {
            ""
        };
        variant::begin(&self.folders.mine, says)
    }
}

/// Returns the failures of a check that were not among those of the check before.
fn new_among(failures: &[check::Failure], before: &[check::Failure]) -> Vec<check::Failure> {
    let new = failures.iter().filter(|failure| !before.contains(failure));
    new.cloned().collect()
}

/// Writes what a change broke as the comment lines its file keeps.
fn recorded(broke: &[check::Failure]) -> String {
    let line =
        |failure: &check::Failure| format!("{BROKE}{}\n", failure.message.replace('\n', " "));
    broke.iter().map(line).collect()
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
    let (does, to) = (operation.name(), operation.subject());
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
    /// Each id the file gave an element in place of another: the new id, then the old.
    pub(crate) was: Vec<(String, String)>,
}

impl Heading {
    /// Returns who made the changes the file holds: one person, or after compacting several.
    pub(crate) fn writers(&self) -> impl Iterator<Item = &str> {
        self.who.iter().flat_map(|who| who.split(AND))
    }

    /// Returns the lines a file that takes this one's place is to keep, as the file writes them:
    /// the ids its changes gave in place of others, and what they broke.
    pub(crate) fn kept(&self) -> String {
        let was = |(new, old): &(String, String)| format!("{WAS}{new} {old}\n");
        let broke = |broke: &String| format!("{BROKE}{broke}\n");
        let lines = self.was.iter().map(was).chain(self.broke.iter().map(broke));
        lines.collect()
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
        for line in comments {
            if let Some(broke) = line.strip_prefix(BROKE) {
                heading.broke.push(broke.to_string());
            }
            if let Some((new, old)) = line.strip_prefix(WAS).and_then(|ids| ids.split_once(' ')) {
                heading.was.push((new.to_string(), old.to_string()));
            }
        }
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
    let views = saved::check(project, kernel, person, &ask.variant);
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
        views,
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
