//! B3, sharing and comparing (DESIGN.md §12): two people work on one variant, a fold that would
//! overrule is caught before it is written, and a comparison says what differs as a list, on the
//! picture and in the checks.

use bench_core::{Bench, Command, Error};
use serde_json::{Value, json};
use std::path::Path;

mod common;
use common::{PERSON, copy, files};

const MODEL: &str = "model:@corner-clinic";
/// The first of the two people, who shares the variant.
const ANN: &str = PERSON;
/// The second, who changes what the first shared.
const BEN: &str = "ben";

fn call(bench: &Bench, person: &str, command: Command, arguments: Value) -> Value {
    bench
        .call(person, command, &arguments)
        .unwrap_or_else(|problem| panic!("{command}: {problem}"))
}

/// Makes one change to the model, as one person, in one variant.
fn change(bench: &Bench, person: &str, variant: &str, change: Value) {
    let ask = json!({ "target": MODEL, "variant": variant, "change": change });
    call(bench, person, Command::Change, ask);
}

fn describe(id: &str, words: &str) -> Value {
    json!({ "do": "set-property", "id": id, "property": "description", "values": [words] })
}

/// Finds the entry of a list whose `key` ends with `value`.
fn entry<'a>(list: &'a Value, key: &str, value: &str) -> &'a Value {
    let mut entries = list.as_array().unwrap().iter();
    let found = entries.find(|entry| {
        entry[key]
            .as_str()
            .is_some_and(|text| text.ends_with(value))
    });
    found.unwrap_or_else(|| panic!("nothing has {key} ending {value}"))
}

/// The names of the files under one folder of a project.
fn names(project: &Path, folder: &str) -> Vec<String> {
    let all = files(project);
    let inside = all.keys().filter_map(|name| name.strip_prefix(folder));
    inside.map(str::to_string).collect()
}

/// Ann changes the surgery's hours and takes the nurses away, and shares it as `longer-hours`.
fn shared_by_ann(name: &str) -> (Bench, std::path::PathBuf) {
    let project = copy(name);
    let bench = Bench::open(&project).unwrap();
    change(
        &bench,
        ANN,
        "common",
        describe("svc-day-surgery", "Weekdays, eight to seven."),
    );
    change(
        &bench,
        ANN,
        "draft",
        json!({ "do": "remove-element", "id": "staff-nurses" }),
    );
    let ask = json!({ "variant": "draft", "name": "longer-hours", "about": "Opening longer." });
    let shared = call(&bench, ANN, Command::Share, ask);
    assert_eq!(shared["written"], true);
    (bench, project)
}

#[test]
fn sharing_moves_a_persons_changes_to_where_everyone_reads_them() {
    let project = copy("share-moves");
    let bench = Bench::open(&project).unwrap();
    change(
        &bench,
        ANN,
        "common",
        describe("svc-day-surgery", "Weekdays, eight to seven."),
    );

    // `draft` is given a proper name when it is shared.
    let unnamed = bench.call(ANN, Command::Share, &json!({ "variant": "draft" }));
    assert!(matches!(unnamed, Err(Error::Invalid(said)) if said.contains("`name`")));

    let ask = json!({ "variant": "draft", "name": "longer-hours", "about": "Opening longer." });
    let shared = call(&bench, ANN, Command::Share, ask);
    assert_eq!(
        (shared["variant"].as_str(), shared["written"].as_bool()),
        (Some("longer-hours"), Some(true))
    );
    assert_eq!(
        shared["files"],
        json!(["variants/longer-hours/0001-set-property-svc-day-surgery.model.yaml"])
    );
    assert_eq!(
        names(&project, "variants/longer-hours/"),
        [
            "0001-set-property-svc-day-surgery.model.yaml",
            "variant.yaml"
        ]
    );
    // Nothing of Ann's own is left, and her folder for it is gone.
    assert!(names(&project, "changes/").is_empty());

    // Ben, who made none of it, reads it, and it says what it is for.
    let variants = call(&bench, BEN, Command::Variants, Value::Null);
    let variant = entry(&variants["variants"], "name", "longer-hours");
    assert_eq!(
        (
            variant["shared"].as_bool(),
            variant["mine"].as_bool(),
            variant["about"].as_str()
        ),
        (Some(true), Some(false), Some("Opening longer."))
    );
    let ask = json!({ "target": MODEL, "variant": "longer-hours", "id": "svc-day-surgery" });
    let surgery = call(&bench, BEN, Command::Thing, ask);
    assert!(surgery.to_string().contains("Weekdays, eight to seven."));

    // There is nothing left to share, and common has nothing to.
    let again = bench.call(ANN, Command::Share, &json!({ "variant": "longer-hours" }));
    assert!(matches!(again, Err(Error::Invalid(said)) if said.contains("no changes of your own")));
    let common = bench.call(ANN, Command::Share, &json!({ "variant": "common" }));
    assert!(matches!(common, Err(Error::Invalid(_))));
}

#[test]
fn a_change_to_a_shared_variant_is_its_makers_own_until_it_is_shared() {
    let (bench, project) = shared_by_ann("share-then-change");
    change(
        &bench,
        BEN,
        "longer-hours",
        describe("staff-gps", "Five partners."),
    );
    assert_eq!(
        names(&project, "changes/"),
        [
            "ben/longer-hours/0001-set-property-staff-gps.model.yaml",
            "ben/longer-hours/variant.yaml"
        ]
    );
    let gps = |person: &str| {
        let ask = json!({ "target": MODEL, "variant": "longer-hours", "id": "staff-gps" });
        call(&bench, person, Command::Thing, ask).to_string()
    };
    assert!(gps(BEN).contains("Five partners."));
    assert!(!gps(ANN).contains("Five partners."));

    // It touches nothing Ann put there, so it folds in, numbered after hers.
    let shared = call(
        &bench,
        BEN,
        Command::Share,
        json!({ "variant": "longer-hours" }),
    );
    assert_eq!(
        (
            shared["written"].as_bool(),
            shared["overrules"].as_array().map(Vec::len)
        ),
        (Some(true), Some(0))
    );
    assert_eq!(
        shared["files"],
        json!(["variants/longer-hours/0003-set-property-staff-gps.model.yaml"])
    );
    assert!(gps(ANN).contains("Five partners."));
    let changes = call(
        &bench,
        ANN,
        Command::Changes,
        json!({ "variant": "longer-hours" }),
    );
    let who: Vec<&str> = changes["changes"]
        .as_array()
        .unwrap()
        .iter()
        .filter_map(|change| change["who"].as_str())
        .collect();
    assert_eq!(who, [BEN, ANN, ANN]);

    // A shared variant keeps its name.
    change(
        &bench,
        BEN,
        "longer-hours",
        describe("staff-gps", "Six partners."),
    );
    let renamed = bench.call(
        BEN,
        Command::Share,
        &json!({ "variant": "longer-hours", "name": "other" }),
    );
    assert!(matches!(renamed, Err(Error::Invalid(said)) if said.contains("keeps its name")));
}

#[test]
fn the_stamp_follows_what_another_program_does_to_a_variant() {
    let (bench, project) = shared_by_ann("stamp-outside");
    let stamp = || {
        let ask = json!({ "variant": "longer-hours" });
        call(&bench, ANN, Command::Stamp, ask)["stamp"].clone()
    };
    let shared = stamp();
    assert_eq!(stamp(), shared, "nothing changed, so the stamp is the same");

    // Another program on the same folder, an agent acting for Ann or her own terminal, makes
    // her first change of her own to the shared variant: a folder that was not there is now read.
    let outside = Bench::open(&project).unwrap();
    let hours = describe("staff-gps", "Five partners.");
    change(&outside, ANN, "longer-hours", hours);
    let changed = stamp();
    assert_ne!(changed, shared, "her own folder for the variant appeared");

    // And shares it: the folder is gone again, and the shared variant has a file more.
    let ask = json!({ "variant": "longer-hours" });
    call(&outside, ANN, Command::Share, ask);
    let shared_again = stamp();
    assert_ne!(
        shared_again, changed,
        "her own folder went into the shared one"
    );
    assert_ne!(shared_again, shared, "which now says more than it did");
}

#[test]
fn a_fold_that_would_overrule_is_caught_before_it_is_written() {
    let (bench, project) = shared_by_ann("share-overrules");
    change(
        &bench,
        BEN,
        "longer-hours",
        describe("svc-day-surgery", "Weekdays, seven to seven."),
    );
    change(
        &bench,
        BEN,
        "longer-hours",
        describe("staff-gps", "Five partners."),
    );
    change(
        &bench,
        BEN,
        "longer-hours",
        json!({ "do": "put-back", "id": "staff-nurses" }),
    );
    let before = files(&project);

    let caught = call(
        &bench,
        BEN,
        Command::Share,
        json!({ "variant": "longer-hours" }),
    );
    assert_eq!(caught["written"], false);
    assert_eq!(files(&project), before, "nothing is written");
    let overrules = &caught["overrules"];
    let hours = entry(overrules, "id", "#svc-day-surgery");
    assert_eq!(
        (
            hours["what"].as_str(),
            hours["property"].as_str(),
            &hours["theirs"],
            &hours["yours"],
            &hours["by"]
        ),
        (
            Some("property"),
            Some("description"),
            &json!(["Weekdays, eight to seven."]),
            &json!(["Weekdays, seven to seven."]),
            &json!([ANN])
        )
    );
    // Ann took the nurses away, and this puts them back.
    let nurses = entry(overrules, "id", "#staff-nurses");
    assert_eq!(
        (nurses["what"].as_str(), &nurses["yours"]),
        (Some("thing"), &json!(["Practice nurses"]))
    );
    // What Ann did not touch is not listed.
    let ids = overrules.as_array().unwrap().iter();
    assert!(
        ids.into_iter()
            .all(|overrule| !overrule["id"].as_str().unwrap().ends_with("#staff-gps"))
    );

    // Said to write all the same, the later fold wins.
    let ask = json!({ "variant": "longer-hours", "overrule": "write" });
    let written = call(&bench, BEN, Command::Share, ask);
    assert_eq!(written["written"], true);
    assert_eq!(written["overrules"], caught["overrules"]);
    let ask = json!({ "target": MODEL, "variant": "longer-hours", "id": "svc-day-surgery" });
    assert!(
        call(&bench, ANN, Command::Thing, ask)
            .to_string()
            .contains("Weekdays, seven to seven.")
    );
}

#[test]
fn changing_what_one_shared_oneself_overrules_nobody() {
    let (bench, _) = shared_by_ann("share-own");
    change(
        &bench,
        ANN,
        "longer-hours",
        describe("svc-day-surgery", "Every day, eight to seven."),
    );
    let shared = call(
        &bench,
        ANN,
        Command::Share,
        json!({ "variant": "longer-hours" }),
    );
    assert_eq!(
        (
            shared["written"].as_bool(),
            shared["overrules"].as_array().map(Vec::len)
        ),
        (Some(true), Some(0))
    );
}

#[test]
fn a_comparison_lists_what_was_added_removed_and_changed() {
    let (bench, _) = shared_by_ann("compare-list");
    change(
        &bench,
        ANN,
        "longer-hours",
        json!({ "do": "add-element", "id": "svc-evening",
        "class": "Service", "properties": { "name": ["Evening clinic"] } }),
    );
    let compared = call(
        &bench,
        ANN,
        Command::Compare,
        json!({ "to": "longer-hours" }),
    );
    assert_eq!(
        (compared["from"].as_str(), compared["to"].as_str()),
        (Some("common"), Some("longer-hours"))
    );
    assert_eq!(
        compared["targets"].as_array().unwrap().len(),
        1,
        "only the model differs"
    );
    let things = &compared["targets"][0]["things"];
    let order: Vec<&str> = things
        .as_array()
        .unwrap()
        .iter()
        .map(|thing| thing["change"].as_str().unwrap())
        .collect();
    assert_eq!(order, ["added", "changed", "changed", "changed", "removed"]);
    assert_eq!(entry(things, "id", "#svc-evening")["change"], "added");
    assert_eq!(entry(things, "id", "#staff-nurses")["change"], "removed");
    let surgery = entry(things, "id", "#svc-day-surgery");
    assert_eq!(
        surgery["details"],
        json!([{ "what": "property", "name": "description",
                 "before": ["Weekdays, half past eight to six."],
                 "after": ["Weekdays, eight to seven."] }])
    );
    // What linked to the nurses no longer does.
    let consult = entry(things, "id", "#proc-consult");
    assert_eq!(
        consult["details"],
        json!([{ "what": "link", "name": "performedBy",
                 "before": ["staff-gps", "staff-nurses"], "after": ["staff-gps"] }])
    );

    // The other way about, what was added is removed; and a version is the same as itself.
    let back = call(
        &bench,
        ANN,
        Command::Compare,
        json!({ "from": "longer-hours", "to": "common" }),
    );
    assert_eq!(
        entry(&back["targets"][0]["things"], "id", "#svc-evening")["change"],
        "removed"
    );
    let same = call(
        &bench,
        ANN,
        Command::Compare,
        json!({ "from": "longer-hours", "to": "longer-hours" }),
    );
    assert_eq!(same["targets"], json!([]));
    // Ben has not Ann's unshared element: two people's readings of one variant differ.
    let bens = call(
        &bench,
        BEN,
        Command::Compare,
        json!({ "to": "longer-hours", "target": MODEL }),
    );
    let ids = bens["targets"][0]["things"].as_array().unwrap().iter();
    assert!(
        ids.into_iter()
            .all(|thing| !thing["id"].as_str().unwrap().ends_with("#svc-evening"))
    );
}

#[test]
fn a_comparison_says_what_the_check_finds_wrong_in_one_and_not_the_other() {
    let project = copy("compare-checks");
    let bench = Bench::open(&project).unwrap();
    call(
        &bench,
        ANN,
        Command::NewVariant,
        json!({ "name": "broken" }),
    );
    // A service of a class the schema has not.
    change(
        &bench,
        ANN,
        "broken",
        json!({ "do": "add-element", "id": "odd", "class": "Nonsense" }),
    );
    let compared = call(&bench, ANN, Command::Compare, json!({ "to": "broken" }));
    let checks = &compared["checks"];
    assert_eq!(checks["only_from"], json!([]));
    assert!(
        !checks["only_to"].as_array().unwrap().is_empty(),
        "{checks}"
    );
    assert_eq!(checks["only_to"][0]["target"], MODEL);
    let back = call(
        &bench,
        ANN,
        Command::Compare,
        json!({ "from": "broken", "to": "common" }),
    );
    assert_eq!(back["checks"]["only_from"], checks["only_to"]);
}

#[test]
fn the_difference_is_marked_on_the_picture() {
    let (bench, _) = shared_by_ann("compare-picture");
    change(
        &bench,
        ANN,
        "longer-hours",
        json!({ "do": "add-element", "id": "svc-evening",
        "class": "Service", "properties": { "name": ["Evening clinic"] } }),
    );
    change(
        &bench,
        ANN,
        "longer-hours",
        json!({ "do": "link", "source": "svc-evening",
        "property": "serves", "target": "pop-working-adults" }),
    );
    let ask = |against: Option<&str>| json!({ "target": MODEL, "variant": "longer-hours", "view": "flow", "against": against });
    let plain = call(&bench, ANN, Command::View, ask(None));
    let marked = call(&bench, ANN, Command::View, ask(Some("common")));
    let svg = marked["svg"].as_str().unwrap();
    let document = roxmltree::Document::parse(svg).unwrap();
    let marks_of = |id: &str| -> Vec<String> {
        let shapes = document.descendants().filter(|node| {
            node.attribute("data-element")
                .is_some_and(|element| element.ends_with(id))
        });
        shapes
            .filter_map(|node| node.attribute("class"))
            .map(str::to_string)
            .collect()
    };
    assert!(
        marks_of("#svc-evening")
            .iter()
            .any(|class| class.contains("added"))
    );
    assert!(
        marks_of("#svc-day-surgery")
            .iter()
            .any(|class| class.contains("changed"))
    );
    // The nurses are not in the variant, and are drawn in from common as removed.
    assert!(
        marks_of("#staff-nurses")
            .iter()
            .any(|class| class.contains("removed"))
    );
    assert!(!plain["svg"].as_str().unwrap().contains("#staff-nurses"));
    assert_eq!(
        marked["things"].as_u64().unwrap(),
        plain["things"].as_u64().unwrap() + 1
    );
    let links = |mark: &str| svg.matches(&format!("class=\"link {mark}\"")).count();
    assert_eq!((links("added"), links("removed")), (1, 2));
    // The key says what the marks mean; a picture that is not compared has none.
    let key = |picture: &Value| -> Vec<String> {
        let names = picture["key"].as_array().unwrap().iter();
        names
            .map(|entry| entry["name"].as_str().unwrap().to_string())
            .collect()
    };
    assert!(key(&marked).ends_with(&["added".into(), "changed".into(), "removed".into()]));
    assert!(!key(&plain).contains(&"removed".to_string()));
    assert!(!plain["svg"].as_str().unwrap().contains("removed"));

    // With no view named, the answer is the text.
    let ask = json!({ "target": MODEL, "variant": "longer-hours", "against": "common" });
    assert_eq!(call(&bench, ANN, Command::View, ask)["kind"], "words");
}

/// Lists the cells of a grid that say what became of them, each with its row's name.
fn differing_cells(grid: &Value) -> Vec<(&str, &Value)> {
    let rows = grid["rows"].as_array().unwrap().iter();
    let cells = rows.zip(grid["cells"].as_array().unwrap());
    cells
        .flat_map(|(row, cells)| {
            let cells = cells.as_array().unwrap().iter();
            cells.map(move |cell| (row.as_str().unwrap(), cell))
        })
        .filter(|(_, cell)| !cell["change"].is_null())
        .collect()
}

#[test]
fn a_cell_of_the_matrix_says_what_became_of_it() {
    // Ann's variant removes the practice nurses, so fewer things link to Staff.
    let (bench, _) = shared_by_ann("compare-cells");
    let matrix = |variant: &str, against: Option<&str>| {
        let ask = json!({ "target": MODEL, "variant": variant, "view": "matrix",
                          "against": against });
        call(&bench, ANN, Command::View, ask)
    };

    // Common alone is set beside nothing, and no cell says anything became of it.
    assert!(differing_cells(&matrix("common", None)).is_empty());

    // By signs: a cell that changed says so, and says nothing of what it was.
    let signed = matrix("longer-hours", None);
    assert_eq!(signed["versions"]["against"]["marking"], "signs");
    let cells = differing_cells(&signed);
    assert!(!cells.is_empty(), "{signed}");
    for (row, cell) in &cells {
        assert!(
            cell["was"].is_null() && cell["change"] != "removed",
            "{row}: {cell}"
        );
    }

    // In full: a cell that changed says what it was, and one that is gone is listed in, empty.
    let full = matrix("longer-hours", Some("common"));
    assert_eq!(full["versions"]["against"]["marking"], "full");
    let cells = differing_cells(&full);
    assert!(cells.len() >= differing_cells(&signed).len());
    for (row, cell) in &cells {
        let (says, was) = (cell["says"].as_str().unwrap(), cell["was"].as_str());
        match cell["change"].as_str().unwrap() {
            "added" => assert!(was.is_none() && !says.is_empty(), "{row}: {cell}"),
            "removed" => assert!(says.is_empty() && was.is_some(), "{row}: {cell}"),
            _ => assert!(was.is_some_and(|was| was != says), "{row}: {cell}"),
        }
    }

    // Seen from common, the same cells differ the other way about.
    let back = matrix("common", Some("longer-hours"));
    assert_eq!(differing_cells(&back).len(), cells.len());
}

#[test]
fn a_thing_says_what_became_of_it() {
    let (bench, _) = shared_by_ann("compare-thing");
    let thing = |variant: &str, against: Option<&str>, id: &str| {
        let ask = json!({ "target": MODEL, "variant": variant, "against": against, "id": id });
        call(&bench, ANN, Command::Thing, ask)["versions"].clone()
    };
    let compared = call(
        &bench,
        ANN,
        Command::Compare,
        json!({ "to": "longer-hours", "target": MODEL }),
    );
    let listed = entry(&compared["targets"][0]["things"], "id", "#svc-day-surgery");

    // In a variant, a thing is set beside common, and says what `compare` says of it.
    let surgery = thing("longer-hours", None, "svc-day-surgery");
    assert_eq!(
        (&surgery["variant"], &surgery["against"]),
        (&json!("longer-hours"), &json!("common"))
    );
    assert_eq!(&surgery["change"], listed);
    assert_eq!(surgery["change"]["details"][0]["name"], "description");

    // One the variant left alone is set beside common all the same, and nothing became of it.
    let gps = thing("longer-hours", None, "staff-gps");
    assert_eq!(
        (&gps["against"], &gps["change"]),
        (&json!("common"), &Value::Null)
    );

    // In common it is set beside nothing, unless a version is asked for: then what the variant
    // removed is, from there to here, added.
    let alone = thing("common", None, "staff-nurses");
    assert_eq!(
        (&alone["against"], &alone["change"]),
        (&Value::Null, &Value::Null)
    );
    let nurses = thing("common", Some("longer-hours"), "staff-nurses");
    assert_eq!(
        (&nurses["against"], &nurses["change"]["change"]),
        (&json!("longer-hours"), &json!("added"))
    );
}

#[test]
fn the_difference_is_marked_in_the_text_and_the_table() {
    let (bench, _) = shared_by_ann("compare-words");
    change(
        &bench,
        ANN,
        "longer-hours",
        json!({ "do": "add-element", "id": "svc-evening", "class": "Service",
                "properties": { "name": ["Evening clinic"] } }),
    );
    let view = |view: &str, against: Option<&str>| {
        let ask = json!({ "target": MODEL, "variant": "longer-hours", "view": view,
                          "against": against });
        call(&bench, ANN, Command::View, ask)
    };

    // The text: each thing says what became of it, and a thing that changed says which lines.
    let text = view("text", Some("common"));
    assert_eq!(text["versions"]["against"]["variant"], "common");
    assert_eq!(text["versions"]["against"]["marking"], "full");
    let things: Vec<&Value> = text["sections"]
        .as_array()
        .unwrap()
        .iter()
        .flat_map(|package| package["things"].as_array().unwrap())
        .collect();
    let thing = |id: &str| {
        let found = things
            .iter()
            .find(|thing| thing["id"].as_str().unwrap().ends_with(id));
        *found.unwrap_or_else(|| panic!("the text has no {id}"))
    };
    assert_eq!(thing("#svc-evening")["change"], "added");
    // The nurses are not in the variant; they are listed as they were, marked removed.
    assert_eq!(thing("#staff-nurses")["change"], "removed");
    assert_eq!(thing("#staff-gps")["change"], Value::Null);
    let surgery = thing("#svc-day-surgery");
    assert_eq!(surgery["change"], "changed");
    let described: Vec<(&str, &str)> = surgery["says"]
        .as_array()
        .unwrap()
        .iter()
        .filter(|line| line["name"] == "description")
        .map(|line| {
            (
                line["change"].as_str().unwrap(),
                line["value"].as_str().unwrap(),
            )
        })
        .collect();
    assert_eq!(
        described,
        [
            ("added", "Weekdays, eight to seven."),
            ("removed", "Weekdays, half past eight to six.")
        ]
    );
    // A link that is gone is listed with the name of what it reached.
    let gone = entry(&thing("#proc-consult")["links"], "to", "#staff-nurses");
    assert_eq!(
        (gone["change"].as_str(), gone["to_name"].as_str()),
        (Some("removed"), Some("Practice nurses"))
    );
    // With no comparison asked for, the variant is set beside common for its signs: things say
    // what became of them, and nothing that was removed is listed in among them.
    let mut plain = view("text", None);
    let versions = plain.as_object_mut().unwrap().remove("versions").unwrap();
    assert_eq!(versions["against"]["marking"], "signs");
    let plain = plain.to_string();
    assert!(plain.contains("\"change\":\"changed\""));
    assert!(!plain.contains("Practice nurses") && !plain.contains("\"removed\""));

    // The changes: the same, of only what differs. Compared with common unless told otherwise.
    let changes = view("changes", None);
    assert_eq!(
        (&changes["view"], &changes["versions"]["against"]["variant"]),
        (&json!("changes"), &json!("common"))
    );
    // Only the bands that hold something that differs are there, in the map's order.
    let names = |section: &Value| -> Vec<String> {
        let things = section["things"].as_array().unwrap().iter();
        things
            .map(|thing| thing["name"].as_str().unwrap().to_string())
            .collect()
    };
    let sections = changes["sections"].as_array().unwrap().iter();
    let differs: Vec<(&str, Vec<String>)> = sections
        .map(|section| (section["title"].as_str().unwrap(), names(section)))
        .collect();
    let section = |title: &'static str, names: &[&str]| {
        (title, names.iter().map(|name| name.to_string()).collect())
    };
    assert_eq!(
        differs,
        [
            section("Services", &["Daytime surgery", "Evening clinic"]),
            section(
                "Who does the work, and how",
                &["Consultation", "Practice nurses"]
            ),
            section("Systems", &["Patient record"]),
        ]
    );
    let ask = json!({ "target": MODEL, "view": "changes" });
    assert_eq!(
        call(&bench, ANN, Command::View, ask)["sections"],
        json!([]),
        "common is as common"
    );

    // The table: a row says what became of it, and one that changed keeps its cells as they were.
    let tables = view("table", Some("common"));
    let table = |name: &str| entry(&tables["tables"], "name", name);
    let row = |class: &str, id: &str| entry(&table(class)["rows"], "id", id);
    assert_eq!(row("Service", "#svc-evening")["change"], "added");
    assert_eq!(row("Staff", "#staff-nurses")["change"], "removed");
    assert_eq!(row("Staff", "#staff-gps")["change"], Value::Null);
    let surgery = row("Service", "#svc-day-surgery");
    let column = |name: &str| {
        let columns = table("Service")["columns"].as_array().unwrap();
        columns.iter().position(|column| column == name).unwrap()
    };
    assert_eq!(surgery["change"], "changed");
    assert_eq!(
        surgery["cells"][column("description")],
        "Weekdays, eight to seven."
    );
    assert_eq!(
        surgery["was"][column("description")],
        "Weekdays, half past eight to six."
    );
    assert_eq!(
        surgery["was"][column("serves")],
        surgery["cells"][column("serves")]
    );
    let consult = row("Process", "#proc-consult");
    let performed = table("Process")["columns"]
        .as_array()
        .unwrap()
        .iter()
        .position(|c| c == "performedBy")
        .unwrap();
    assert_eq!(
        (
            consult["was"][performed].as_str(),
            consult["cells"][performed].as_str()
        ),
        (
            Some("General practitioners; Practice nurses"),
            Some("General practitioners")
        )
    );
}
