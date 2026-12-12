//! B8, out (DESIGN.md §12): Northvale, the large project, and the budget on what is drawn (§5.6).
//! A large model opens folded; a person who asks for all of it is given it; and where there is
//! nothing to fold, the things are listed instead of drawn.

use bench_core::{Bench, Command};
use serde_json::{Value, json};
use std::path::Path;

const PERSON: &str = "tester";
const LARGE: &str = "model:@northvale-home-first";

fn northvale() -> Bench {
    Bench::open(&Path::new(env!("CARGO_MANIFEST_DIR")).join("../../examples/northvale")).unwrap()
}

fn view(bench: &Bench, arguments: Value) -> Value {
    bench.call(PERSON, Command::View, &arguments).unwrap()
}

/// The ids in an answer's list, as text.
fn ids<'a>(answer: &'a Value, list: &str) -> Vec<&'a str> {
    let listed = answer[list].as_array().unwrap();
    listed.iter().map(|id| id.as_str().unwrap()).collect()
}

#[test]
fn northvale_is_sound_and_every_link_in_its_texts_leads_somewhere() {
    let bench = northvale();
    let library = bench.call(PERSON, Command::Library, &json!({})).unwrap();
    let targets = ids_of(&library);
    for model in ["today", "home-first", "hospital-led", "do-minimum"] {
        assert!(targets.contains(&format!("model:@northvale-{model}")));
    }
    assert!(targets.contains(&"schema:@northvale-profile".to_string()));
    let checked = bench.call(PERSON, Command::Check, &json!({})).unwrap();
    for part in ["failures", "texts", "skipped"] {
        assert_eq!(checked[part], json!([]), "{part}: {}", checked[part]);
    }
    let texts = bench.call(PERSON, Command::Texts, &json!({})).unwrap();
    assert_eq!(texts["texts"].as_array().unwrap().len(), 8);
}

/// The targets a library lists.
fn ids_of(library: &Value) -> Vec<String> {
    let listed = library["ids"].as_array().unwrap();
    let target = |id: &Value| id["target"].as_str().unwrap().to_string();
    listed.iter().map(target).collect()
}

#[test]
fn views_says_how_much_a_picture_may_hold() {
    let bench = northvale();
    let catalogue = bench
        .call(PERSON, Command::Views, &json!({"target": LARGE}))
        .unwrap();
    let budget = &catalogue["budget"];
    assert!(budget["links"].as_u64().unwrap() < budget["things"].as_u64().unwrap());
}

#[test]
fn a_large_model_opens_folded() {
    let bench = northvale();
    let budget = bench
        .call(PERSON, Command::Views, &json!({"target": LARGE}))
        .unwrap()["budget"]
        .clone();
    let folded = view(&bench, json!({"target": LARGE, "view": "flow"}));
    assert_eq!(folded["kind"], "picture");
    let over = &folded["over"];
    assert_eq!(over["kept"], "folded");
    assert!(over["links"].as_u64() > budget["links"].as_u64());
    assert!(over["says"].as_str().unwrap().starts_with("Folded: "));
    // Every package is one box, and the picture is within the budget.
    let containers = ids(&folded, "containers");
    assert!(containers.contains(&"package::Operations"));
    assert_eq!(ids(&folded, "shut"), containers);
    assert_eq!(folded["things"].as_u64().unwrap(), containers.len() as u64);
    assert!(folded["links"].as_u64() <= budget["links"].as_u64());
    for package in &containers {
        let shut_box = format!("data-element=\"{package}\"");
        assert!(folded["svg"].as_str().unwrap().contains(&shut_box));
    }
}

#[test]
fn a_person_opens_a_package_or_asks_for_everything_and_is_given_it() {
    let bench = northvale();
    let folded = view(&bench, json!({"target": LARGE, "view": "flow"}));
    let mut shut = ids(&folded, "shut");
    shut.retain(|id| *id != "package::Operations");
    let one_open = view(
        &bench,
        json!({"target": LARGE, "view": "flow", "shut": shut}),
    );
    assert_eq!(one_open["over"], Value::Null);
    assert_eq!(ids(&one_open, "shut"), shut);
    assert!(one_open["things"].as_u64() > folded["things"].as_u64());

    let everything = view(&bench, json!({"target": LARGE, "view": "flow", "shut": []}));
    assert_eq!(everything["over"], Value::Null);
    assert_eq!(everything["things"], folded["over"]["things"]);
    assert_eq!(everything["links"], folded["over"]["links"]);
}

#[test]
fn with_nothing_to_fold_the_things_are_listed_with_their_links() {
    let bench = northvale();
    let listed = view(
        &bench,
        json!({"target": LARGE, "view": "flow", "group": ""}),
    );
    assert_eq!(
        (&listed["kind"], &listed["view"]),
        (&json!("tables"), &json!("flow"))
    );
    assert_eq!(listed["over"]["kept"], "listed");
    assert_eq!(listed["row"], "element");
    let tables = listed["tables"].as_array().unwrap();
    let services = tables.iter().find(|table| table["name"] == "Service");
    let services = services.expect("the things are listed by class");
    assert_eq!(services["columns"], json!(["Links in", "Links out"]));
    let rows: usize = tables
        .iter()
        .map(|t| t["rows"].as_array().unwrap().len())
        .sum();
    assert_eq!(rows as u64, listed["over"]["things"].as_u64().unwrap());
    // A row is a thing to select, and from it to look around.
    let row = &services["rows"][0];
    let around = json!({"target": LARGE, "view": "neighbourhood", "focus": row["id"]});
    assert_eq!(view(&bench, around)["over"], Value::Null);
}

#[test]
fn a_small_picture_is_drawn_as_it_always_was() {
    let bench = northvale();
    for small in ["map", "overview"] {
        let drawn = view(&bench, json!({"target": LARGE, "view": small}));
        assert_eq!(
            (&drawn["kind"], &drawn["over"]),
            (&json!("picture"), &Value::Null)
        );
        assert_eq!(drawn["shut"], json!([]));
    }
}

#[test]
fn the_large_model_is_told_in_the_order_of_its_map() {
    let bench = northvale();
    let text = view(&bench, json!({"target": LARGE, "view": "text"}));
    let sections = text["sections"].as_array().unwrap();
    let titles: Vec<&str> = sections
        .iter()
        .map(|s| s["title"].as_str().unwrap())
        .collect();
    assert_eq!(titles[..3], ["People", "What they need", "Services"]);
    assert_eq!(titles.last(), Some(&"Not on the map"));
}

#[test]
fn every_model_together_is_looked_at_as_one_and_filtered_down() {
    let bench = northvale();
    let library = bench.call(PERSON, Command::Library, &json!({})).unwrap();
    // Offered where there is more than one model, and it is not one of the library's own.
    let together = library["together"].as_str().unwrap();
    assert!(!ids_of(&library).contains(&together.to_string()));

    // It holds what every model holds: more than the largest alone.
    let things = |target: &str| {
        view(&bench, json!({"target": target, "view": "flow"}))["over"]["things"].clone()
    };
    assert!(things(together).as_u64() > things(LARGE).as_u64());
    // Large, it opens folded, as any large model does: nothing is drawn that cannot be read.
    let all = view(&bench, json!({"target": together, "view": "flow"}));
    assert_eq!(all["over"]["kept"], "folded");

    // Filtered down, it is small enough to draw whole.
    let only = json!({"form": {"classes": ["Population"]}});
    let few = view(
        &bench,
        json!({"target": together, "view": "flow", "select": only}),
    );
    assert_eq!(few["over"], Value::Null);
    assert!(few["selected"]["kept"].as_u64().unwrap() > 0);

    // A query of it is written as a query of one model is: `default:` is the models' schema.
    let count = "SELECT ?e WHERE { ?e a/rdfs:subClassOf* default:Population }";
    let asked = json!({"target": together, "query": count});
    let answer = bench.call(PERSON, Command::Query, &asked).unwrap();
    assert_eq!(
        json!(answer["found"]["rows"].as_array().unwrap().len()),
        few["selected"]["kept"]
    );

    // It is looked at and asked of, and not changed.
    let change = json!({"do": "add-element", "id": "svc-x", "class": "Service"});
    let refused = bench.call(
        PERSON,
        Command::Change,
        &json!({"target": together, "change": change}),
    );
    assert!(
        refused
            .unwrap_err()
            .to_string()
            .contains("every model together")
    );
    // And the whole check does not count it as a model of the project's.
    let checked = bench.call(PERSON, Command::Check, &json!({})).unwrap();
    assert_eq!(checked["failures"], json!([]));
}

#[test]
fn a_project_of_one_model_is_offered_nothing_together() {
    let clinic = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../examples/corner-clinic");
    let library = Bench::open(&clinic)
        .unwrap()
        .call(PERSON, Command::Library, &json!({}));
    assert_eq!(library.unwrap()["together"], Value::Null);
}
