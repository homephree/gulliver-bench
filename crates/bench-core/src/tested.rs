//! Common's regression tests, run on a variant (DESIGN.md §4.8).
//!
//! Common carries its tests in `tests/`: files of Gulliver's own tests, each a question with the
//! answer the agreed model must give. A test file is for the schema or model its `id` names, or
//! its file's name where it gives none.
//!
//! A variant that means to change an answer changes the test that holds it: it carries a file
//! of the same name in a `tests/` folder of its own, which is read in place of common's. So the
//! tests that are run on a variant are common's, with the variant's in their place, and each test
//! says whether the variant added it, changed it or took it away.

use crate::Error;
use crate::compare::Change;
use crate::kernel::{self, Kernel, Reading, TestOutcome, TestRun};
use crate::library::{Kind, Target, test_files};
use crate::project::Project;
use serde::Serialize;
use serde_json::Value;
use std::collections::BTreeMap;
use std::path::{Path, PathBuf};
use ts_rs::TS;

/// The folder of a variant that holds the test files it changes.
pub(crate) const TESTS_FOLDER: &str = "tests";

/// One of common's tests, as it stands in a variant.
#[derive(Debug, Clone, Serialize, TS)]
#[ts(export_to = "answers.ts")]
pub struct Tested {
    /// The test file, as the project shows it: common's, or the variant's that is read in its
    /// place.
    pub file: String,
    /// The schema or model the file's tests are run on, as a command takes it. Nothing, when
    /// the file names none that is on the library.
    pub target: Option<String>,
    /// The test's id.
    pub id: String,
    /// What became of it when it was run on the variant. Nothing for a test the variant takes
    /// away, which is not run.
    pub outcome: Option<TestOutcome>,
    /// What went wrong, or what was found in place of what was expected.
    pub detail: Option<String>,
    /// What the variant did to the test: added it, changed it, or removed it. Nothing for a
    /// test that is common's own, as it is.
    pub change: Option<Change>,
}

impl Tested {
    /// Returns whether the test stops an adoption: it was run, and does not hold.
    pub fn is_unmet(&self) -> bool {
        self.outcome.is_some_and(TestOutcome::is_unmet)
    }
}

/// One test file in force: common's own, or a variant's in its place.
pub(crate) struct TestFile {
    /// Where it is under `tests/`: what makes a variant's file stand in for common's.
    pub(crate) name: PathBuf,
    /// Common's file of that name, if common has one.
    pub(crate) common: Option<PathBuf>,
    /// The variant's file of that name, if it changes it.
    pub(crate) variant: Option<PathBuf>,
}

impl TestFile {
    /// Returns the file that is read: the variant's where it has one.
    fn in_force(&self) -> &Path {
        let file = self.variant.as_ref().or(self.common.as_ref());
        file.expect("a test file is common's or the variant's")
    }
}

/// Lists the test files in force for a variant: common's, with the variant's in their place.
/// `folder` is the variant's own folder, or nothing for common alone.
pub(crate) fn files(project: &Project, folder: Option<&Path>) -> Vec<TestFile> {
    let under = |root: &Path| -> BTreeMap<PathBuf, PathBuf> {
        let mut found = Vec::new();
        test_files(root, &mut found);
        let named = |file: PathBuf| Some((file.strip_prefix(root).ok()?.to_path_buf(), file));
        found.into_iter().filter_map(named).collect()
    };
    let mut common = under(&project.tests);
    let mut variant = folder
        .map(|folder| under(&folder.join(TESTS_FOLDER)))
        .unwrap_or_default();
    let names: Vec<PathBuf> = common.keys().chain(variant.keys()).cloned().collect();
    let mut files: Vec<TestFile> = Vec::new();
    for name in names {
        let (common, variant) = (common.remove(&name), variant.remove(&name));
        if common.is_some() || variant.is_some() {
            files.push(TestFile {
                name,
                common,
                variant,
            });
        }
    }
    files
}

/// Reads a test file as plain YAML. A file that cannot be read says nothing.
fn read(file: &Path) -> Value {
    let text = std::fs::read_to_string(file).unwrap_or_default();
    serde_saphyr::from_str(&text).unwrap_or(Value::Null)
}

/// Returns one test's id with the test, as its file writes it.
fn by_id(case: &Value) -> Option<(String, &Value)> {
    Some((case["id"].as_str()?.to_string(), case))
}

/// Returns a test file's tests by id, each as it is written.
fn cases(file: &Value) -> BTreeMap<String, &Value> {
    let tests = file["tests"].as_array().map(Vec::as_slice);
    tests.unwrap_or_default().iter().filter_map(by_id).collect()
}

/// Finds the schema or model a test file is for: the one its `id` names, or its file's name
/// where it gives none. A model of that id before a schema of it.
fn target_of(kernel: &mut Kernel, test_file: &TestFile, written: &Value) -> Option<Target> {
    let file_name = test_file.name.file_name()?.to_str()?;
    let stem = file_name.split(".test.").next()?;
    let id = written["id"].as_str().unwrap_or(stem);
    let listed = kernel.listing().ok()?.entries;
    let named = |kind: Kind| {
        let of_kind =
            |listed: &kernel::Listed| listed.target.kind == kind && listed.target.id == id;
        listed
            .iter()
            .find(|listed| of_kind(listed))
            .map(|listed| listed.target.clone())
    };
    named(Kind::Model).or_else(|| named(Kind::Schema))
}

/// Runs the tests in force on a reading of the library, and says of each what became of it and
/// what the variant did to it. `folder` is the variant's own folder, or nothing for common
/// alone.
///
/// # Errors
///
/// [`Error::Project`] when Gulliver cannot read the library or one of the test files.
pub(crate) fn run(
    project: &Project,
    directory: &Path,
    reading: &Reading,
    folder: Option<&Path>,
) -> Result<Vec<Tested>, Error> {
    let mut kernel = Kernel::open(directory, reading.clone())?;
    let mut tested = Vec::new();
    for test_file in files(project, folder) {
        let in_force = read(test_file.in_force());
        let before = test_file.common.as_deref().map(read).unwrap_or(Value::Null);
        let (now, was) = (cases(&in_force), cases(&before));
        let target = target_of(&mut kernel, &test_file, &in_force);
        let ran: Vec<TestRun> = match &target {
            Some(target) => kernel::test(directory, reading, target, test_file.in_force())?,
            None => Vec::new(),
        };
        let shown = project.shown(test_file.in_force());
        let entry = |id: &str, outcome, detail, change| Tested {
            file: shown.clone(),
            target: target.as_ref().map(Target::to_string),
            id: id.to_string(),
            outcome,
            detail,
            change,
        };
        let changed = test_file.variant.is_some();
        for run in ran {
            let change = match (was.get(&run.id), now.get(&run.id)) {
                _ if !changed => None,
                (None, _) => Some(Change::Added),
                (Some(was), Some(now)) if was != now => Some(Change::Changed),
                _ => None,
            };
            tested.push(entry(&run.id, Some(run.outcome), run.detail, change));
        }
        let removed = was.keys().filter(|id| changed && !now.contains_key(*id));
        tested.extend(removed.map(|id| entry(id, None, None, Some(Change::Removed))));
    }
    Ok(tested)
}
