//! B2a, using it (DESIGN.md §12): a target opens as text and has a table, anything is found by
//! name, what a variant changed is marked, a failure of the check names its thing, and a folder is
//! looked at and made a project.

use bench_core::{Bench, Command, Error};
use serde_json::{Value, json};
use std::path::{Path, PathBuf};

mod common;
use common::{PERSON, copy, demo, files};

const MODEL: &str = "model:@corner-clinic";
const SCHEMA: &str = "schema:@phase";

fn call(bench: &Bench, command: Command, arguments: Value) -> Value {
    bench
        .call(PERSON, command, &arguments)
        .unwrap_or_else(|problem| panic!("{command}: {problem}"))
}

/// Finds the entry of a list whose `key` is `value`.
fn entry<'a>(list: &'a Value, key: &str, value: &str) -> &'a Value {
    let entries = list.as_array().unwrap().iter();
    let found = entries.into_iter().find(|entry| entry[key] == value);
    found.unwrap_or_else(|| panic!("nothing has {key} = {value}"))
}

/// An empty folder beside the copies of Corner Clinic, for a test to make a project in.
fn scratch(name: &str) -> PathBuf {
    let folder = Path::new(env!("CARGO_TARGET_TMPDIR"))
        .parent()
        .unwrap()
        .join(format!("b2a-{name}"));
    let _ = std::fs::remove_dir_all(&folder);
    folder
}

#[test]
fn a_target_opens_as_text_with_every_thing_and_what_it_says() {
    let bench = Bench::open(&demo()).unwrap();
    let text = call(&bench, Command::View, json!({ "target": MODEL }));
    assert_eq!(
        (text["kind"].as_str(), text["view"].as_str()),
        (Some("words"), Some("text"))
    );
    // A model in a project with a legend is told in the order of its map's bands.
    assert_eq!(text["by"], "bands");
    let services = entry(&text["sections"], "title", "Services");
    let surgery = entry(&services["things"], "name", "Daytime surgery");
    assert_eq!(surgery["class"], "Service");
    assert!(
        surgery["id"]
            .as_str()
            .unwrap()
            .ends_with("#svc-day-surgery")
    );
    assert!(!surgery["says"].as_array().unwrap().is_empty());
    let link = &surgery["links"][0];
    assert!(link["name"].is_string() && link["to"].is_string() && link["to_name"].is_string());
    assert!(link["words"].is_string());

    // A schema: each class with what its properties hold; one that refers says which class.
    let text = call(&bench, Command::View, json!({ "target": SCHEMA }));
    assert_eq!(text["by"], "packages");
    let operations = entry(&text["sections"], "title", "Operations");
    let service = entry(&operations["things"], "name", "Service");
    let serves = entry(&service["says"], "name", "serves");
    assert_eq!(serves["value"], "Population");
    assert!(serves["to"].as_str().unwrap().ends_with("#Population"));
    assert_eq!(
        entry(&service["links"], "name", "extends")["to_name"],
        "Element"
    );
    assert_eq!(
        text["sections"].as_array().unwrap().last().unwrap()["title"],
        "No package"
    );
}

#[test]
fn a_table_has_a_row_for_each_element_and_a_column_for_each_property() {
    let bench = Bench::open(&demo()).unwrap();
    let tables = call(
        &bench,
        Command::View,
        json!({ "target": MODEL, "view": "table" }),
    );
    assert_eq!(
        (tables["kind"].as_str(), tables["row"].as_str()),
        (Some("tables"), Some("element"))
    );
    let services = entry(&tables["tables"], "name", "Service");
    let columns = services["columns"].as_array().unwrap();
    for row in services["rows"].as_array().unwrap() {
        assert_eq!(row["cells"].as_array().unwrap().len(), columns.len());
    }
    let surgery = entry(&services["rows"], "name", "Daytime surgery");
    assert!(
        surgery["id"]
            .as_str()
            .unwrap()
            .ends_with("#svc-day-surgery")
    );
    // A link is a column too, and its cell names what it reaches.
    let serves = columns
        .iter()
        .position(|column| column == "serves")
        .unwrap();
    assert!(!surgery["cells"][serves].as_str().unwrap().is_empty());

    // A schema: a table for each class, a row for each property.
    let tables = call(
        &bench,
        Command::View,
        json!({ "target": SCHEMA, "view": "table" }),
    );
    assert_eq!(tables["row"], "property");
    let service = entry(&tables["tables"], "name", "Service");
    assert!(service["id"].as_str().unwrap().ends_with("#Service"));
    assert_eq!(
        entry(&service["rows"], "name", "serves")["cells"][0],
        "Population"
    );
}

#[test]
fn the_catalogue_says_what_form_each_view_takes() {
    let bench = Bench::open(&demo()).unwrap();
    let catalogue = call(&bench, Command::Views, json!({ "target": MODEL }));
    let form = |name: &str| entry(&catalogue["views"], "name", name)["form"].clone();
    assert_eq!(catalogue["views"][0]["name"], "text");
    assert_eq!(
        [form("text"), form("table"), form("flow"), form("matrix")],
        ["words", "tables", "picture", "grid"]
    );
}

#[test]
fn anything_on_the_library_is_found_by_part_of_its_name_or_id() {
    let bench = Bench::open(&demo()).unwrap();
    let found = call(&bench, Command::Find, json!({ "text": "SURGERY" }));
    let hit = entry(&found["hits"], "target", MODEL);
    assert_eq!(
        (hit["thing"]["name"].as_str(), hit["package"].as_str()),
        (Some("Daytime surgery"), Some("Operations"))
    );
    // A class is found as an element is, and a name that begins with the text comes first.
    let found = call(&bench, Command::Find, json!({ "text": "serv" }));
    assert_eq!(found["hits"][0]["thing"]["name"], "Service");
    assert_eq!(found["hits"][0]["kind"], "schema");
    assert_eq!(found["more"], false);
    let by_id = call(&bench, Command::Find, json!({ "text": "svc-day" }));
    assert_eq!(by_id["hits"].as_array().unwrap().len(), 1);
    assert!(
        call(&bench, Command::Find, json!({ "text": "zzzz" }))["hits"]
            .as_array()
            .unwrap()
            .is_empty()
    );
    let nothing = bench
        .call(PERSON, Command::Find, &json!({ "text": "  " }))
        .unwrap_err();
    assert!(matches!(nothing, Error::Invalid(_)));
}

#[test]
fn what_a_variant_added_or_changed_is_marked_and_common_has_no_marks() {
    let bench = Bench::open(&copy("marks")).unwrap();
    let change = |change: Value| {
        call(
            &bench,
            Command::Change,
            json!({ "target": MODEL, "change": change }),
        )
    };
    change(
        json!({ "do": "add-element", "id": "svc-evening", "class": "Service",
                   "properties": { "name": ["Evening surgery"] } }),
    );
    change(
        json!({ "do": "set-property", "id": "svc-day-surgery", "property": "description",
                   "values": ["Open in the day."] }),
    );
    let marks = |variant: &str| -> Vec<(String, String)> {
        let contents = call(
            &bench,
            Command::Contents,
            json!({ "target": MODEL, "variant": variant }),
        );
        let packages = contents["packages"].as_array().unwrap().iter();
        let things = packages.flat_map(|package| package["things"].as_array().unwrap());
        let marked = things.filter(|thing| !thing["change"].is_null());
        let mut marks: Vec<(String, String)> = marked
            .map(|thing| {
                (
                    thing["short"].as_str().unwrap().into(),
                    thing["change"].as_str().unwrap().into(),
                )
            })
            .collect();
        marks.sort();
        marks
    };
    assert_eq!(
        marks("draft"),
        [
            ("svc-day-surgery".into(), "changed".into()),
            ("svc-evening".into(), "added".into())
        ]
    );
    assert!(marks("common").is_empty());

    // A schema's class is marked when it is described, which changes none of its properties.
    call(
        &bench,
        Command::Change,
        json!({ "target": SCHEMA, "variant": "draft",
        "change": { "do": "describe", "name": "Service", "description": "Something done for people." } }),
    );
    let contents = call(
        &bench,
        Command::Contents,
        json!({ "target": SCHEMA, "variant": "draft" }),
    );
    let operations = entry(&contents["packages"], "name", "Operations");
    assert_eq!(
        entry(&operations["things"], "name", "Service")["change"],
        "changed"
    );
    assert!(entry(&operations["things"], "name", "Staff")["change"].is_null());
}

#[test]
fn a_failure_of_the_check_names_the_thing_it_is_about() {
    let bench = Bench::open(&copy("mentions")).unwrap();
    let take = json!({ "do": "take-value", "id": "con-lease", "property": "name" });
    let changed = call(
        &bench,
        Command::Change,
        json!({ "target": MODEL, "change": take }),
    );
    let things = changed["broke"][0]["things"].as_array().unwrap();
    assert_eq!(things.len(), 1, "{changed}");
    assert_eq!(things[0]["name"], "con-lease");
    assert!(
        changed["broke"][0]["message"]
            .as_str()
            .unwrap()
            .contains(things[0]["id"].as_str().unwrap())
    );
    // The list of changes says the same of what is still wrong.
    let changes = call(&bench, Command::Changes, json!({ "variant": "draft" }));
    assert_eq!(changes["failures"][0]["things"][0]["name"], "con-lease");
}

/// Copies PHASe's schemas, as Corner Clinic's library has them fetched, into an empty folder: a
/// library that is beside a new project and not in it.
fn phase_beside(name: &str) -> PathBuf {
    let folder = scratch(name);
    std::fs::create_dir_all(&folder).unwrap();
    let demo = Bench::open(&demo()).unwrap();
    let library = call(&demo, Command::Library, Value::Null);
    let schemas = entry(&library["ids"], "id", "phase")["files"].clone();
    for file in schemas.as_array().unwrap() {
        let named = file.as_str().unwrap();
        let read = call(&demo, Command::ReadFile, json!({ "file": named }));
        let name = Path::new(named).file_name().unwrap();
        std::fs::write(folder.join(name), read["text"].as_str().unwrap()).unwrap();
    }
    folder
}

#[test]
fn with_no_project_open_a_folder_is_looked_at_and_made_a_project() {
    let folder = scratch("new");
    std::fs::create_dir_all(folder.join("models")).unwrap();
    for (name, text) in files(&demo().join("models")) {
        std::fs::write(folder.join("models").join(name), text).unwrap();
    }
    let before = files(&folder);
    let bench = Bench::empty().unwrap();
    let refused = bench
        .call(PERSON, Command::Library, &Value::Null)
        .unwrap_err();
    assert_eq!(refused, Error::NoProject);
    assert!(refused.to_string().starts_with("no project is open"));
    assert!(bench.call(PERSON, Command::Commands, &Value::Null).is_ok());

    // Looking writes nothing, and says what is there and what is missing.
    let survey = call(&bench, Command::Survey, json!({ "folder": folder }));
    assert_eq!(files(&folder), before);
    assert!(survey["project"].is_null() && survey["library"].is_null());
    assert_eq!(
        survey["entries"],
        json!([{ "entry": "models/*.model.yaml", "kind": "model", "files": 5 }])
    );
    assert_eq!(survey["ids"][0]["id"], "corner-clinic");
    assert_eq!(
        survey["wanted"],
        json!(["phase"]),
        "the models are written against PHASe, which is not here"
    );

    // Making it writes two files and changes none; the new project is then the open one.
    phase_beside("new-phase");
    let phase = "../b2a-new-phase/*.schema.yaml";
    let made = call(
        &bench,
        Command::NewProject,
        json!({
            "folder": folder, "title": "A new clinic", "library": [phase, "models/*.model.yaml"]
        }),
    );
    let after = files(&folder);
    let new: Vec<&String> = after
        .keys()
        .filter(|path| !before.contains_key(*path))
        .collect();
    assert_eq!(new, ["bench.yaml", "gulliver.yaml"]);
    assert!(
        before
            .iter()
            .all(|(path, text)| after.get(path) == Some(text))
    );
    assert_eq!(made["wrote"].as_array().unwrap().len(), 2);
    assert_eq!(made["project"]["title"], "A new clinic");
    assert_eq!(
        call(&bench, Command::Project, Value::Null)["title"],
        "A new clinic"
    );
    let library = call(&bench, Command::Library, Value::Null);
    assert_eq!(library["ids"].as_array().unwrap().len(), 2);
    assert_eq!(
        call(&bench, Command::View, json!({ "target": MODEL }))["kind"],
        "words"
    );

    // It is a project now: made again it is refused, and looked at again it says so.
    let again = bench
        .call(PERSON, Command::NewProject, &json!({ "folder": folder }))
        .unwrap_err();
    assert!(matches!(&again, Error::Invalid(why) if why.contains("is a project already")));
    let survey = call(&bench, Command::Survey, json!({ "folder": folder }));
    assert!(survey["project"].as_str().unwrap().ends_with("bench.yaml"));
}

#[test]
fn a_project_that_cannot_be_opened_is_not_made_and_nothing_is_left() {
    let folder = scratch("broken");
    let bench = Bench::empty().unwrap();
    let asked = json!({ "folder": folder, "library": ["nowhere/at-all.model.yaml"] });
    let refused = bench.call(PERSON, Command::NewProject, &asked).unwrap_err();
    assert!(
        matches!(&refused, Error::Invalid(why) if why.starts_with("the project was not made")),
        "{refused:?}"
    );
    assert!(
        !folder.exists(),
        "the folder that was made is taken away again"
    );
    assert!(
        bench.call(PERSON, Command::Project, &Value::Null).is_err(),
        "and no project is open"
    );

    // A folder with a library file of its own keeps it, and is not given another.
    let folder = scratch("has-library");
    std::fs::create_dir_all(&folder).unwrap();
    std::fs::write(folder.join("gulliver.yaml"), "library: []\n").unwrap();
    let both = json!({ "folder": folder, "library": ["models"] });
    let refused = bench.call(PERSON, Command::NewProject, &both).unwrap_err();
    assert!(matches!(&refused, Error::Invalid(why) if why.contains("Leave `library` out")));
    let made = call(&bench, Command::NewProject, json!({ "folder": folder }));
    assert_eq!(made["wrote"].as_array().unwrap().len(), 1);
    assert_eq!(
        std::fs::read_to_string(folder.join("gulliver.yaml")).unwrap(),
        "library: []\n"
    );
    let relative = bench
        .call(PERSON, Command::Survey, &json!({ "folder": "models" }))
        .unwrap_err();
    assert!(matches!(relative, Error::Invalid(_)));
}

#[test]
fn open_puts_another_project_in_place_of_the_open_one() {
    let (first, second) = (copy("open-first"), copy("open-second"));
    let bench = Bench::open(&first).unwrap();
    let directory = |bench: &Bench| call(bench, Command::Project, Value::Null)["directory"].clone();
    assert_eq!(directory(&bench), json!(first.canonicalize().unwrap()));
    let opened = call(&bench, Command::Open, json!({ "project": second }));
    assert_eq!(
        opened["file"],
        json!(second.canonicalize().unwrap().join("bench.yaml"))
    );
    assert_eq!(directory(&bench), json!(second.canonicalize().unwrap()));
    // A project that is not there is refused, and the open one stays.
    let missing = bench
        .call(
            PERSON,
            Command::Open,
            &json!({ "project": "/no/such/place" }),
        )
        .unwrap_err();
    assert!(matches!(missing, Error::NotFound(_)));
    assert_eq!(directory(&bench), json!(second.canonicalize().unwrap()));
}

#[test]
fn a_file_that_is_not_there_cannot_be_shown() {
    let bench = Bench::open(&demo()).unwrap();
    let refused = bench
        .call(
            PERSON,
            Command::Reveal,
            &json!({ "file": "models/none.model.yaml" }),
        )
        .unwrap_err();
    assert!(matches!(&refused, Error::NotFound(why) if why.contains("models/none.model.yaml")));
}
