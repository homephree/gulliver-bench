//! Saved views (docs/QUERY-VIEWS.md, step Q2): a view is kept, found again, shared and adopted;
//! of views of one name the nearest stands; it is written only in a person's own changes; and one
//! that names what is not there is reported.

use bench_core::{Bench, Command, ErrorKind};
use serde_json::{Value, json};
use std::path::Path;

mod common;
use common::{PERSON, copy, files};

const MODEL: &str = "model:@corner-clinic";
/// The variant the tests work in.
const EVENING: &str = "evening";
/// The name the bench makes from the title the tests keep a view under.
const NAME: &str = "the-services";

fn call(bench: &Bench, command: Command, arguments: Value) -> Value {
    bench
        .call(PERSON, command, &arguments)
        .unwrap_or_else(|problem| panic!("{command} {arguments}: {problem}"))
}

/// Asks for what is to be refused, and answers the kind of refusal and what it says.
fn refused(bench: &Bench, command: Command, arguments: Value) -> (ErrorKind, String) {
    let problem = bench.call(PERSON, command, &arguments).unwrap_err();
    (problem.kind(), problem.to_string())
}

/// What `view` is asked for the model's things of some classes, as a table.
fn of_classes(classes: &[&str]) -> Value {
    json!({ "target": MODEL, "view": "table", "select": { "form": { "classes": classes } } })
}

/// Keeps a view of the model's services in a version, under the title the tests use.
fn keep(bench: &Bench, variant: &str, view: Value) -> Value {
    let ask = json!({ "variant": variant, "title": "The services", "view": view });
    call(bench, Command::SaveView, ask)
}

/// A copy of Corner Clinic with a variant begun.
fn opened(name: &str) -> (Bench, std::path::PathBuf) {
    let project = copy(name);
    let bench = Bench::open(&project).unwrap();
    let about = json!({ "name": EVENING, "about": "Opening in the evening." });
    call(&bench, Command::NewVariant, about);
    (bench, project)
}

/// The saved views of a version, as `saved-views` lists them.
fn saved(bench: &Bench, variant: &str) -> Vec<Value> {
    let listed = call(bench, Command::SavedViews, json!({ "variant": variant }));
    listed["views"].as_array().unwrap().clone()
}

/// How many rows a table view has: how many things it is of.
fn rows(shown: &Value) -> usize {
    let tables = shown["tables"].as_array().unwrap().iter();
    tables
        .map(|table| table["rows"].as_array().unwrap().len())
        .sum()
}

/// Writes a saved view's file by hand, as a person or an agent may.
fn write(project: &Path, file: &str, text: &str) {
    let path = project.join(file);
    std::fs::create_dir_all(path.parent().unwrap()).unwrap();
    std::fs::write(path, text).unwrap();
}

#[test]
fn a_view_is_kept_in_my_changes_and_found_again() {
    let (bench, project) = opened("saving-kept");
    let before = files(&project);
    let stamp = call(&bench, Command::Stamp, json!({ "variant": EVENING }));

    let kept = keep(&bench, EVENING, of_classes(&["Service"]));
    let file = format!("changes/{PERSON}/{EVENING}/views/{NAME}.view.yaml");
    assert_eq!(
        (&kept["name"], &kept["file"], &kept["replaced"]),
        (&json!(NAME), &json!(file), &json!(false))
    );
    assert_eq!(kept["selected"]["kept"], 2);
    // One file was written, and it is among the person's own changes.
    let after = files(&project);
    let new: Vec<&String> = after
        .keys()
        .filter(|path| !before.contains_key(*path))
        .collect();
    assert_eq!(new, [&file]);
    // The stamp moves, so that a page that is open lists it.
    assert_ne!(
        call(&bench, Command::Stamp, json!({ "variant": EVENING })),
        stamp
    );

    let views = saved(&bench, EVENING);
    assert_eq!(views.len(), 1);
    let view = &views[0];
    assert_eq!(
        (
            &view["name"],
            &view["title"],
            &view["whose"],
            &view["change"]
        ),
        (
            &json!(NAME),
            &json!("The services"),
            &json!("mine"),
            &json!("added")
        )
    );
    assert_eq!(
        (&view["of"], &view["problems"]),
        (&json!(MODEL), &json!([]))
    );
    assert!(
        saved(&bench, "common").is_empty(),
        "common has no such view"
    );

    // Asked for by name it shows what was kept, and so does what the list says to ask.
    let by_name = call(
        &bench,
        Command::View,
        json!({ "saved": NAME, "variant": EVENING }),
    );
    assert_eq!((&by_name["kind"], rows(&by_name)), (&json!("tables"), 2));
    let mut as_listed = view["ask"].clone();
    as_listed["variant"] = EVENING.into();
    assert_eq!(call(&bench, Command::View, as_listed), by_name);
    // Anything else the call says stands in place of what was kept.
    let ask = json!({ "saved": NAME, "variant": EVENING, "view": "text" });
    assert_eq!(call(&bench, Command::View, ask)["kind"], "words");

    // Kept again under the name, the person's own file is written over.
    let again = keep(&bench, EVENING, of_classes(&["Service", "Staff"]));
    assert_eq!(again["replaced"], true);
    let by_name = call(
        &bench,
        Command::View,
        json!({ "saved": NAME, "variant": EVENING }),
    );
    assert!(rows(&by_name) > 2);
}

#[test]
fn a_view_kept_of_common_goes_into_the_draft() {
    let project = copy("saving-draft");
    let bench = Bench::open(&project).unwrap();
    let mut view = of_classes(&["Service"]);
    view["direction"] = "DOWN".into();
    view["against"] = "common".into();
    let kept = keep(&bench, "common", view);
    assert_eq!(kept["variant"], "draft");
    // What was set is kept, and the version it was compared with is not.
    let ask = &saved(&bench, "draft")[0]["ask"];
    assert_eq!(ask["direction"], "DOWN");
    assert_eq!(
        (&ask["against"], &ask["variant"]),
        (&Value::Null, &Value::Null)
    );
}

#[test]
fn the_nearest_stands_and_it_is_shared_and_adopted_with_its_variant() {
    let (bench, project) = opened("saving-shared");
    keep(&bench, EVENING, of_classes(&["Service"]));
    call(&bench, Command::Share, json!({ "variant": EVENING }));
    let shared = format!("variants/{EVENING}/views/{NAME}.view.yaml");
    assert!(project.join(&shared).is_file(), "sharing carries the view");
    let view = &saved(&bench, EVENING)[0];
    assert_eq!(
        (&view["whose"], &view["file"]),
        (&json!("variant"), &json!(shared))
    );

    // The shared variant's view is not removed by the bench; one of my own stands before it.
    let remove = json!({ "variant": EVENING, "name": NAME });
    let (kind, why) = refused(&bench, Command::RemoveView, remove.clone());
    assert_eq!(kind, ErrorKind::Invalid, "{why}");
    assert!(why.contains("not a view of your own"), "{why}");
    let mine = keep(&bench, EVENING, of_classes(&["Staff"]));
    assert_eq!(mine["replaced"], false);
    let view = &saved(&bench, EVENING)[0];
    assert_eq!(
        (&view["whose"], &view["change"]),
        (&json!("mine"), &json!("added"))
    );
    assert!(project.join(&shared).is_file(), "the shared view is left");
    // Mine removed, the shared one stands again.
    let removed = call(&bench, Command::RemoveView, remove.clone());
    assert_eq!(removed["stands"], "variant");
    assert_eq!(saved(&bench, EVENING)[0]["whose"], "variant");
    let (kind, _) = refused(
        &bench,
        Command::RemoveView,
        json!({ "variant": EVENING, "name": "none" }),
    );
    assert_eq!(kind, ErrorKind::NotFound);

    // Adopted, it is common's.
    let adopt = json!({ "variant": EVENING, "write": "yes" });
    let adopted = call(&bench, Command::Adopt, adopt);
    assert_eq!(adopted["outcome"], "adopted");
    let commons = format!("views/{NAME}.view.yaml");
    let how = adopted["files"].as_array().unwrap().iter();
    let hows: Vec<(&Value, &Value)> = how.map(|file| (&file["file"], &file["how"])).collect();
    assert_eq!(hows, [(&json!(commons), &json!("new"))]);
    assert!(!project.join(&shared).exists(), "the variant is gone");
    let view = &saved(&bench, "common")[0];
    assert_eq!(
        (&view["whose"], &view["change"]),
        (&json!("common"), &Value::Null)
    );
}

#[test]
fn a_view_that_names_what_is_not_there_is_reported() {
    let (bench, project) = opened("saving-problems");
    let folder = format!("changes/{PERSON}/{EVENING}/views");
    let gone = "title: Nurses\nof: model:@corner-clinic\nselect:\n  form:\n    classes: [Nurse]\n";
    write(&project, &format!("{folder}/nurses.view.yaml"), gone);
    write(&project, &format!("{folder}/broken.view.yaml"), "title: [");
    let elsewhere = "title: Elsewhere\nof: model:@another-clinic\n";
    write(
        &project,
        &format!("{folder}/elsewhere.view.yaml"),
        elsewhere,
    );
    let no_view = "title: No such view\nof: model:@corner-clinic\nshow: spiral\n";
    write(&project, &format!("{folder}/spiral.view.yaml"), no_view);

    let views = saved(&bench, EVENING);
    let problems = |name: &str| {
        let view = views.iter().find(|view| view["name"] == name).unwrap();
        view["problems"].as_array().unwrap().clone()
    };
    for name in ["nurses", "broken", "elsewhere", "spiral"] {
        assert_eq!(problems(name).len(), 1, "{name}: {:?}", problems(name));
    }
    assert!(problems("nurses")[0].as_str().unwrap().contains("Nurse"));
    assert!(
        problems("broken")[0]
            .as_str()
            .unwrap()
            .contains("cannot be read")
    );
    assert!(
        problems("elsewhere")[0]
            .as_str()
            .unwrap()
            .contains("another-clinic")
    );

    // The check and the variant's changes list them, each with its file.
    let checked = call(&bench, Command::Check, json!({ "variant": EVENING }));
    let named = |listed: &Value| -> Vec<String> {
        let problems = listed["views"].as_array().unwrap().iter();
        problems
            .map(|problem| problem["view"].as_str().unwrap().to_string())
            .collect()
    };
    assert_eq!(named(&checked), ["broken", "elsewhere", "nurses", "spiral"]);
    assert_eq!(
        checked["views"][2]["file"],
        format!("{folder}/nurses.view.yaml")
    );
    let changes = call(&bench, Command::Changes, json!({ "variant": EVENING }));
    assert_eq!(named(&changes).len(), 4);

    // A view that cannot be run is not kept at all.
    let before = files(&project);
    let unkept = |view: Value| {
        let ask = json!({ "variant": EVENING, "title": "Not kept", "view": view });
        refused(&bench, Command::SaveView, ask)
    };
    let (kind, why) =
        unkept(json!({ "target": MODEL, "select": { "query": "SELECT ?e WHERE {" } }));
    assert_eq!(kind, ErrorKind::Invalid, "{why}");
    let (_, why) = unkept(json!({ "target": MODEL, "view": "spiral" }));
    assert!(why.contains("spiral"), "{why}");
    let (_, why) = unkept(json!({ "target": MODEL, "sideways": true }));
    assert!(why.contains("sideways"), "{why}");
    let (kind, _) = unkept(json!({ "view": "table" }));
    assert_eq!(kind, ErrorKind::Invalid);
    let untitled = json!({ "variant": EVENING, "title": " ", "view": of_classes(&["Service"]) });
    assert!(
        refused(&bench, Command::SaveView, untitled)
            .1
            .contains("title")
    );
    assert_eq!(
        files(&project),
        before,
        "a view that is refused writes nothing"
    );
}

#[test]
fn a_text_shows_a_saved_view() {
    let (bench, _) = opened("saving-text");
    keep(&bench, EVENING, of_classes(&["Service"]));
    let markdown = format!("![The services](view:saved/{NAME})\n\n![Gone](view:saved/gone)\n");
    let ask = json!({ "variant": EVENING, "name": "why", "markdown": markdown });
    let text = call(&bench, Command::WriteText, ask);
    let html = text["html"].as_str().unwrap();
    assert!(
        html.contains("&quot;saved&quot;:&quot;the-services&quot;"),
        "{html}"
    );
    let problems = text["problems"].as_array().unwrap();
    assert_eq!(problems.len(), 1, "{problems:?}");
    assert!(problems[0]["says"].as_str().unwrap().contains("gone"));
}

#[test]
fn a_view_made_by_asking_runs_and_says_where_it_came_from() {
    let (bench, _) = opened("saving-asked");
    // What an agent does with a request in words: it finds a query, and keeps it with the words.
    let asked = "everyone who works here";
    let query = "SELECT ?e WHERE { ?e a/rdfs:subClassOf* default:Staff }";
    let ask = json!({ "variant": EVENING, "title": "Who works here", "prompt": asked,
                      "view": { "target": MODEL, "view": "table", "select": { "query": query } } });
    let kept = call(&bench, Command::SaveView, ask);
    assert!(kept["selected"]["kept"].as_u64().unwrap() > 0, "{kept}");
    assert_eq!(kept["selected"]["warnings"], json!([]));

    let view = &saved(&bench, EVENING)[0];
    assert_eq!(
        (&view["prompt"], &view["problems"]),
        (&json!(asked), &json!([]))
    );
    let shown = call(
        &bench,
        Command::View,
        json!({ "saved": "who-works-here", "variant": EVENING }),
    );
    assert_eq!(json!(rows(&shown)), kept["selected"]["kept"]);

    // Kept again by a person who changed it, it still says the words it was made from.
    let mut again = view["ask"].clone();
    again["view"] = "text".into();
    let ask = json!({ "variant": EVENING, "title": "Who works here", "name": "who-works-here",
                      "prompt": view["prompt"], "view": again });
    assert_eq!(call(&bench, Command::SaveView, ask)["replaced"], true);
    assert_eq!(saved(&bench, EVENING)[0]["prompt"], asked);

    // The skill that says how is one of the skills.
    let skill = call(&bench, Command::Skill, json!({ "name": "making-a-view" }));
    assert!(skill["body"].to_string().contains("save-view"), "{skill}");
}
