//! B4, compact (DESIGN.md §4.6, §12): a long variant made short. The files that replace a
//! variant's changes say what the changes said, and nothing is replaced until that is proved.

mod common;

use bench_core::{Bench, Command, Error};
use common::{PERSON, copy, files};
use serde_json::{Value, json};
use std::path::{Path, PathBuf};

const MODEL: &str = "model:@corner-clinic";
const SCHEMA: &str = "schema:@phase";
/// The variant the tests work in.
const EVENING: &str = "evening";
/// A second person, who changes what the first shared.
const BEN: &str = "ben";

fn call(bench: &Bench, person: &str, command: Command, arguments: Value) -> Value {
    bench
        .call(person, command, &arguments)
        .unwrap_or_else(|problem| panic!("{command}: {problem}"))
}

/// Makes one change to a target in the variant, as one person.
fn change(bench: &Bench, person: &str, target: &str, change: Value) {
    let ask = json!({ "target": target, "variant": EVENING, "change": change.clone() });
    let made = bench.call(person, Command::Change, &ask);
    made.unwrap_or_else(|problem| panic!("{change}: {problem}"));
}

/// A run of changes to the model, as a person makes them over an afternoon: things set and set
/// again, added and taken away again, in three of the model's packages.
fn model_changes() -> Vec<Value> {
    let describe = |id: &str, words: &str| json!({ "do": "set-property", "id": id, "property": "description", "values": [words] });
    let link = |does: &str, source: &str, property: &str, target: &str| json!({ "do": does, "source": source, "property": property, "target": target });
    vec![
        json!({ "do": "add-element", "id": "svc-evening", "class": "Service",
                "properties": { "name": ["Evening clinic"] } }),
        describe("svc-evening", "One evening a week."),
        describe("svc-evening", "Two evenings a week."),
        link("link", "svc-evening", "serves", "pop-working-adults"),
        link("link", "svc-evening", "serves", "pop-carers"),
        link("unlink", "svc-evening", "serves", "pop-carers"),
        // Added and then removed: it leaves nothing.
        json!({ "do": "add-element", "id": "svc-saturday", "class": "Service",
                "properties": { "name": ["Saturday clinic"] } }),
        json!({ "do": "remove-element", "id": "svc-saturday" }),
        // Removed and then put back: it leaves nothing either.
        json!({ "do": "remove-element", "id": "staff-nurses" }),
        json!({ "do": "put-back", "id": "staff-nurses" }),
        json!({ "do": "remove-element", "id": "staff-reception" }),
        json!({ "do": "take-value", "id": "staff-gps", "property": "description" }),
        link("unlink", "svc-day-surgery", "serves", "pop-carers"),
        // Two other packages.
        describe("pop-carers", "People who look after someone at home."),
        describe("int-evening-opening", "Open two evenings a week."),
        link("link", "svc-evening", "addresses", "need-out-of-hours"),
    ]
}

/// A run of changes to the schema: a class added to and described twice, a property changed.
fn schema_changes() -> Vec<Value> {
    vec![
        json!({ "do": "add-class", "name": "Clinic", "package": "Operations",
                "extends": ["Service"], "description": "A place people are seen." }),
        json!({ "do": "add-property", "class": "Clinic", "name": "opens", "range": "string",
                "description": "When it is open." }),
        json!({ "do": "allow", "class": "Clinic", "property": "opens", "range": "string",
                "multivalued": true }),
        json!({ "do": "add-link-type", "name": "refersTo", "source": ["Service"],
                "target": ["Service"], "description": "One service sends people to another." }),
        json!({ "do": "add-class", "name": "Rota", "package": "Delivery" }),
        json!({ "do": "add-property", "class": "Rota", "name": "covers", "range": "Clinic" }),
    ]
}

/// A copy of Corner Clinic with a variant one person has made a long run of changes in.
fn worked_on(name: &str) -> (Bench, PathBuf) {
    let project = copy(name);
    let bench = Bench::open(&project).unwrap();
    let about = json!({ "name": EVENING, "about": "Opening in the evening." });
    call(&bench, PERSON, Command::NewVariant, about);
    for each in schema_changes() {
        change(&bench, PERSON, SCHEMA, each);
    }
    for each in model_changes() {
        change(&bench, PERSON, MODEL, each);
    }
    (bench, project)
}

/// Returns the names of the change files in a folder of the project, in order.
fn change_files(project: &Path, folder: &str) -> Vec<String> {
    let within = format!("{folder}/");
    let named = |path: &String| path.strip_prefix(&within).map(str::to_string);
    let all = files(project);
    let names = all.keys().filter_map(named);
    names.filter(|name| name != "variant.yaml").collect()
}

/// Returns where two answers first differ, as a path into them, with what each says there.
fn first_difference(one: &Value, other: &Value, at: &str) -> Option<String> {
    match (one, other) {
        (Value::Object(one), Value::Object(other)) if one.len() == other.len() => {
            let fields = one
                .iter()
                .map(|(name, value)| (name, value, other.get(name)));
            let mut found = fields.filter_map(|(name, value, held)| {
                first_difference(value, held.unwrap_or(&Value::Null), &format!("{at}.{name}"))
            });
            found.next()
        }
        (Value::Array(one), Value::Array(other)) if one.len() == other.len() => {
            let pairs = one.iter().zip(other).enumerate();
            let mut found = pairs.filter_map(|(index, (one, other))| {
                first_difference(one, other, &format!("{at}[{index}]"))
            });
            found.next()
        }
        _ if one == other => None,
        _ => Some(format!("{at}: {one} is not {other}")),
    }
}

/// Checks that the bench says of a variant what it said before.
fn assert_says_the_same(now: &[Value], before: &[Value]) {
    let named = [
        "compare",
        "model text",
        "model table",
        "model map",
        "model flow",
        "schema text",
        "schema table",
        "schema inheritance",
        "check",
    ];
    assert_eq!(now.len(), named.len());
    for ((now, before), name) in now.iter().zip(before).zip(named) {
        assert_eq!(first_difference(before, now, name), None);
    }
}

/// Everything the bench says of the variant that does not name a file: how it differs from
/// common, the model and the schema as words and as pictures, and what the check finds.
fn said(bench: &Bench, person: &str) -> Vec<Value> {
    let view = |target: &str, view: &str| {
        let ask = json!({ "target": target, "variant": EVENING, "view": view });
        call(bench, person, Command::View, ask)
    };
    let changes = call(
        bench,
        person,
        Command::Changes,
        json!({ "variant": EVENING }),
    );
    vec![
        call(bench, person, Command::Compare, json!({ "to": EVENING })),
        view(MODEL, "text"),
        view(MODEL, "table"),
        view(MODEL, "map"),
        view(MODEL, "flow"),
        view(SCHEMA, "text"),
        view(SCHEMA, "table"),
        view(SCHEMA, "inheritance"),
        changes["failures"].clone(),
    ]
}

#[test]
fn a_long_variant_is_made_short_and_says_the_same() {
    let (bench, project) = worked_on("compact-short");
    let mine = format!("changes/{PERSON}/{EVENING}");
    let long = change_files(&project, &mine);
    assert_eq!(long.len(), schema_changes().len() + model_changes().len());
    let before = said(&bench, PERSON);
    let offered = call(
        &bench,
        PERSON,
        Command::Changes,
        json!({ "variant": EVENING }),
    );
    assert_eq!(offered["compact"], json!(["mine"]));

    let compacted = call(
        &bench,
        PERSON,
        Command::Compact,
        json!({ "variant": EVENING }),
    );
    assert_eq!(
        (
            &compacted["written"],
            &compacted["differs"],
            &compacted["of"]
        ),
        (&json!(true), &json!([]), &json!("mine"))
    );
    assert_eq!(compacted["replaced"].as_array().unwrap().len(), long.len());

    // One file for each schema or model and package, and nothing else of the old run.
    let short = change_files(&project, &mine);
    assert_eq!(
        short,
        [
            "0001-compact-phase.schema.yaml",
            "0002-compact-phase-delivery.schema.yaml",
            "0003-compact-phase-operations.schema.yaml",
            "0004-compact-corner-clinic-interest.model.yaml",
            "0005-compact-corner-clinic-operations.model.yaml",
            "0006-compact-corner-clinic-policy.model.yaml",
        ]
    );
    let shown: Vec<String> = short.iter().map(|name| format!("{mine}/{name}")).collect();
    assert_eq!(compacted["files"], json!(shown));
    assert!(
        !project
            .join(format!("changes/{PERSON}/.{EVENING}-compacting"))
            .exists()
    );
    // What the variant is for is not a change, and stays.
    assert!(project.join(&mine).join("variant.yaml").is_file());

    // The variant says what it said.
    assert_says_the_same(&said(&bench, PERSON), &before);

    // What was added and then removed is gone, and a property set twice has its last value.
    let operations =
        &files(&project)[&format!("{mine}/0005-compact-corner-clinic-operations.model.yaml")];
    let operations = String::from_utf8_lossy(operations);
    assert!(!operations.contains("svc-saturday") && !operations.contains("staff-nurses"));
    assert!(operations.contains("Two evenings a week.") && !operations.contains("One evening"));
    let first = operations.lines().next().unwrap();
    assert!(
        first.starts_with(&format!("# {PERSON}, "))
            && first.ends_with(": the changes to `corner-clinic`, in Operations, compacted"),
        "{first}"
    );
}

#[test]
fn what_is_compacted_is_worked_on_as_before() {
    let (bench, project) = worked_on("compact-then");
    let mine = format!("changes/{PERSON}/{EVENING}");
    let of_variant = json!({ "variant": EVENING });
    call(&bench, PERSON, Command::Compact, of_variant.clone());

    // The changes are listed as the files there now are, and there is nothing left to compact.
    let listed = call(&bench, PERSON, Command::Changes, of_variant.clone());
    assert_eq!(listed["changes"].as_array().unwrap().len(), 6);
    assert_eq!(listed["compact"], json!([]));
    let what = listed["changes"][0]["what"].as_str().unwrap();
    assert_eq!(what, "the changes to `corner-clinic`, in Policy, compacted");
    let again = bench
        .call(PERSON, Command::Compact, &of_variant)
        .unwrap_err();
    assert!(
        matches!(&again, Error::Invalid(why) if why.contains("compact already")),
        "{again}"
    );
    // A compacted file is many changes, and is not taken back as one.
    let undo = bench.call(PERSON, Command::Undo, &of_variant).unwrap_err();
    assert!(
        matches!(&undo, Error::Invalid(why) if why.contains("have been compacted")),
        "{undo}"
    );

    // A change made now is the next file, can be undone, and can be compacted in.
    let describe = json!({ "do": "set-property", "id": "svc-evening", "property": "description",
                           "values": ["Three evenings a week."] });
    change(&bench, PERSON, MODEL, describe.clone());
    let files = change_files(&project, &mine);
    assert_eq!(files.len(), 7);
    assert!(
        files[6].starts_with("0007-set-property-svc-evening"),
        "{files:?}"
    );
    call(&bench, PERSON, Command::Undo, of_variant.clone());
    change(&bench, PERSON, MODEL, describe);
    let before = said(&bench, PERSON);
    let compacted = call(&bench, PERSON, Command::Compact, of_variant);
    assert_eq!(compacted["written"], true);
    assert_eq!(change_files(&project, &mine).len(), 6);
    assert_says_the_same(&said(&bench, PERSON), &before);
}

#[test]
fn a_shared_variant_is_compacted_for_everyone() {
    let (bench, project) = worked_on("compact-shared");
    let of_variant = json!({ "variant": EVENING });
    call(&bench, PERSON, Command::Share, of_variant.clone());
    // Ben changes what was shared; his changes are his own, read after the shared ones.
    let describe = json!({ "do": "set-property", "id": "svc-evening", "property": "description",
                           "values": ["Every weekday evening."] });
    change(&bench, BEN, MODEL, describe);
    let remove = json!({ "do": "remove-element", "id": "svc-evening" });
    change(&bench, BEN, MODEL, remove);
    let (as_tester, as_ben) = (said(&bench, PERSON), said(&bench, BEN));
    let bens = change_files(&project, &format!("changes/{BEN}/{EVENING}"));

    // Ben has nothing of the tester's to compact by default: his own two changes are his.
    let shared = json!({ "variant": EVENING, "of": "shared" });
    let compacted = call(&bench, BEN, Command::Compact, shared);
    assert_eq!(
        (&compacted["written"], &compacted["of"]),
        (&json!(true), &json!("shared"))
    );
    assert_eq!(
        change_files(&project, &format!("variants/{EVENING}")).len(),
        6
    );
    assert!(
        project
            .join(format!("variants/{EVENING}/variant.yaml"))
            .is_file()
    );

    // Everyone reads what they read before, and Ben's own changes are as he left them.
    assert_says_the_same(&said(&bench, PERSON), &as_tester);
    assert_says_the_same(&said(&bench, BEN), &as_ben);
    assert_eq!(
        change_files(&project, &format!("changes/{BEN}/{EVENING}")),
        bens
    );

    // His own changes compact too: an element changed and then removed is only removed.
    let compacted = call(&bench, BEN, Command::Compact, of_variant);
    assert_eq!(compacted["written"], true);
    assert_eq!(
        change_files(&project, &format!("changes/{BEN}/{EVENING}")),
        ["0001-compact-corner-clinic-operations.model.yaml"]
    );
    assert_says_the_same(&said(&bench, BEN), &as_ben);
}

#[test]
fn a_compacted_file_still_says_who_made_its_changes() {
    let (bench, project) = worked_on("compact-who");
    let of_variant = json!({ "variant": EVENING });
    call(&bench, PERSON, Command::Share, of_variant.clone());
    let describe = |words: &str| json!({ "do": "set-property", "id": "pop-working-adults", "property": "description", "values": [words] });
    change(&bench, BEN, MODEL, describe("Adults in work."));
    call(&bench, BEN, Command::Share, of_variant.clone());
    let shared = json!({ "variant": EVENING, "of": "shared" });
    call(&bench, BEN, Command::Compact, shared);

    // The file for the package both of them changed names both.
    let interest = format!("variants/{EVENING}/0004-compact-corner-clinic-interest.model.yaml");
    let text = String::from_utf8(files(&project)[&interest].clone()).unwrap();
    let first = text.lines().next().unwrap();
    assert!(
        first.starts_with(&format!("# {BEN} and {PERSON}, ")),
        "{first}"
    );
    let listed = call(&bench, PERSON, Command::Changes, of_variant.clone());
    let changes = listed["changes"].as_array().unwrap();
    let of_interest = changes
        .iter()
        .find(|change| change["file"] == interest.as_str());
    assert_eq!(of_interest.unwrap()["who"], format!("{BEN} and {PERSON}"));

    // Sharing over it names who would be overruled: the other one, and not the pair.
    change(&bench, PERSON, MODEL, describe("Adults of working age."));
    let held = call(&bench, PERSON, Command::Share, of_variant);
    assert_eq!(held["written"], false);
    assert_eq!(held["overrules"][0]["by"], json!([BEN]));
}

#[test]
fn there_must_be_something_to_compact() {
    let project = copy("compact-nothing");
    let bench = Bench::open(&project).unwrap();
    let refused = |ask: Value| match bench.call(PERSON, Command::Compact, &ask) {
        Err(Error::Invalid(why)) => why,
        other => panic!("{ask}: {other:?}"),
    };
    assert!(refused(json!({ "variant": "common" })).contains("common has no changes"));
    assert!(refused(json!({ "variant": "nowhere" })).contains("no changes of your own"));
    let about = json!({ "name": EVENING, "about": "Opening in the evening." });
    call(&bench, PERSON, Command::NewVariant, about);
    let shared = json!({ "variant": EVENING, "of": "shared" });
    assert!(refused(shared).contains("is not shared"));
}

/// A file written by hand that says something the bench does not write: a link with an id of
/// its own, which is a thing in the model as an element is.
const BY_HAND: &str = "# tester, 2026-12-11 10:00: a link with a name of its own\n\
    id: corner-clinic\n\
    schemas: [default:@phase]\n\
    relationships:\n\
    \x20 - {id: link-surgery-carers, type: serves, source: svc-day-surgery, target: pop-carers,\n\
    \x20    properties: {description: [\"On two mornings.\"]}}\n";

#[test]
fn a_compaction_that_cannot_be_proved_writes_nothing() {
    let project = copy("compact-broken");
    let bench = Bench::open(&project).unwrap();
    let about = json!({ "name": EVENING, "about": "Opening in the evening." });
    call(&bench, PERSON, Command::NewVariant, about);
    let describe = json!({ "do": "set-property", "id": "svc-day-surgery",
                           "property": "description", "values": ["Weekdays, seven to seven."] });
    change(&bench, PERSON, MODEL, describe);
    let mine = format!("changes/{PERSON}/{EVENING}");
    let by_hand = project
        .join(&mine)
        .join("0002-link-svc-day-surgery.model.yaml");
    std::fs::write(by_hand, BY_HAND).unwrap();
    let before = files(&project);

    let compacted = call(
        &bench,
        PERSON,
        Command::Compact,
        json!({ "variant": EVENING }),
    );

    // The answer says what the new files would not have said, and nothing was replaced.
    assert_eq!(compacted["written"], false);
    let differs = compacted["differs"].as_array().unwrap();
    assert!(!differs.is_empty());
    for differs in differs {
        assert_eq!(
            (&differs["target"], &differs["only"]),
            (&json!(MODEL), &json!("before")),
            "{differs}"
        );
        let subject = differs["subject"].as_str().unwrap();
        assert!(subject.ends_with("#link-surgery-carers"), "{differs}");
    }
    assert_eq!(compacted["replaced"].as_array().unwrap().len(), 2);
    assert_eq!(files(&project), before);
}
