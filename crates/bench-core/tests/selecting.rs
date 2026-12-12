//! Views of a selection (docs/QUERY-VIEWS.md, step Q1): each way of saying which things are kept
//! keeps what it says; every view of the catalogue shows a selection; and a selection of a variant
//! is compared as everything is.

use bench_core::{Bench, Command, ErrorKind};
use serde_json::{Value, json};
use std::collections::BTreeSet;

mod common;
use common::{PERSON, copy, files};

const MODEL: &str = "model:@corner-clinic";
const SCHEMA: &str = "schema:@phase";
/// The variant the tests work in.
const EVENING: &str = "evening";
/// The two services Corner Clinic has, by the last part of their ids.
const SERVICES: [&str; 2] = ["svc-day-surgery", "svc-prescriptions"];

fn call(bench: &Bench, command: Command, arguments: Value) -> Value {
    bench
        .call(PERSON, command, &arguments)
        .unwrap_or_else(|problem| panic!("{command} {arguments}: {problem}"))
}

fn list(value: &Value) -> &Vec<Value> {
    value
        .as_array()
        .unwrap_or_else(|| panic!("not a list: {value}"))
}

fn count(value: &Value) -> u64 {
    value
        .as_u64()
        .unwrap_or_else(|| panic!("not a number: {value}"))
}

/// Asks for a view of the model with a selection, and whatever else `more` says.
fn view_of(bench: &Bench, view: &str, select: Value, more: Value) -> Value {
    let mut ask = json!({ "target": MODEL, "view": view, "select": select });
    let (ask_map, more) = (ask.as_object_mut().unwrap(), more.as_object().unwrap());
    ask_map.extend(more.clone());
    call(bench, Command::View, ask)
}

/// The last part of the id of every thing a table view lists: what a selection kept.
fn listed(bench: &Bench, select: Value, more: Value) -> BTreeSet<String> {
    let tables = view_of(bench, "table", select, more);
    let rows = list(&tables["tables"])
        .iter()
        .flat_map(|table| list(&table["rows"]));
    rows.map(|row| {
        let id = row["id"].as_str().unwrap();
        id.rsplit('#').next().unwrap().to_string()
    })
    .collect()
}

fn ids(names: &[&str]) -> BTreeSet<String> {
    names.iter().map(|name| name.to_string()).collect()
}

/// The last part of the id of every thing a query's first variable names.
fn asked(bench: &Bench, variant: &str, query: &str) -> BTreeSet<String> {
    let ask = json!({ "target": MODEL, "variant": variant, "query": query });
    let found = call(bench, Command::Query, ask);
    let rows = list(&found["found"]["rows"]).iter();
    rows.map(|row| {
        let id = row[0].as_str().unwrap();
        id.rsplit('#').next().unwrap().to_string()
    })
    .collect()
}

/// A copy of Corner Clinic in which the tester has a variant with an evening clinic added.
fn worked_on(name: &str) -> Bench {
    let bench = Bench::open(&copy(name)).unwrap();
    let about = json!({ "name": EVENING, "about": "Opening in the evening." });
    call(&bench, Command::NewVariant, about);
    let evening = json!({ "do": "add-element", "id": "svc-evening", "class": "Service",
                          "properties": { "name": ["Evening clinic"] } });
    change(&bench, MODEL, evening);
    bench
}

fn change(bench: &Bench, target: &str, change: Value) {
    let ask = json!({ "target": target, "variant": EVENING, "change": change });
    call(bench, Command::Change, ask);
}

#[test]
fn each_way_of_selecting_keeps_what_it_says() {
    let bench = Bench::open(&copy("selecting-kinds")).unwrap();
    let services = ids(&SERVICES);

    let by_form = json!({ "form": { "classes": ["Service"] } });
    assert_eq!(listed(&bench, by_form.clone(), json!({})), services);

    let query = "SELECT ?name ?e WHERE { ?e a default:Service ; default:name ?name }";
    let by_query = json!({ "query": query });
    assert_eq!(listed(&bench, by_query, json!({})), services);

    // A viewpoint keeps what Gulliver says it does: `selectable` lists it with how much.
    let offered = call(&bench, Command::Selectable, json!({ "target": MODEL }));
    let operations = list(&offered["viewpoints"])
        .iter()
        .find(|viewpoint| viewpoint["id"] == "phase-operations")
        .unwrap_or_else(|| panic!("PHASe's viewpoints are not offered: {offered}"));
    let by_viewpoint = json!({ "viewpoint": "phase-operations" });
    let flow = view_of(&bench, "flow", by_viewpoint.clone(), json!({}));
    assert_eq!(flow["selected"]["kept"], operations["things"]);
    assert_eq!(flow["things"], operations["things"]);
    assert_eq!(flow["links"], operations["links"]);
    assert!(listed(&bench, by_viewpoint, json!({})).is_superset(&services));

    // The answer says how much was kept, of how much.
    let flow = view_of(&bench, "flow", by_form, json!({}));
    assert_eq!(flow["selected"]["kept"], 2);
    assert_eq!(flow["selected"]["of"], offered["things"]);
    assert_eq!(flow["things"], 2);
}

#[test]
fn a_form_keeps_the_things_of_which_everything_it_says_holds() {
    let bench = Bench::open(&copy("selecting-form")).unwrap();
    let by = |form: Value| listed(&bench, json!({ "form": form }), json!({}));
    let everything = by(json!({}));
    assert_eq!(
        everything.len(),
        25,
        "a form that says nothing keeps everything"
    );

    // A link at one end is what a query finds at that end.
    let owned = asked(
        &bench,
        "common",
        "SELECT DISTINCT ?e WHERE { ?e default:ownedBy ?o }",
    );
    let owners = asked(
        &bench,
        "common",
        "SELECT DISTINCT ?o WHERE { ?e default:ownedBy ?o }",
    );
    assert!(!owned.is_empty() && !owners.is_empty());
    let owned_by = |end: &str| json!([{ "link": "ownedBy", "end": end }]);
    assert_eq!(by(json!({ "has": owned_by("leaves") })), owned);
    assert_eq!(by(json!({ "has": owned_by("arrives") })), owners);
    let either: BTreeSet<String> = owned.union(&owners).cloned().collect();
    assert_eq!(by(json!({ "has": [{ "link": "ownedBy" }] })), either);
    let unowned: BTreeSet<String> = everything.difference(&owned).cloned().collect();
    assert_eq!(by(json!({ "lacks": owned_by("leaves") })), unowned);

    // Text is found in a name, capitals or not; and everything said must hold at once.
    assert_eq!(by(json!({ "says": "DAYTIME" })), ids(&["svc-day-surgery"]));
    let both = json!({ "classes": ["Service"], "says": "prescriptions" });
    assert_eq!(by(both), ids(&["svc-prescriptions"]));
    assert!(by(json!({ "classes": ["Risk"], "says": "prescriptions" })).is_empty());

    // A package keeps the elements of its classes.
    let operations = by(json!({ "packages": ["Operations"] }));
    assert!(operations.is_superset(&ids(&SERVICES)) && operations.len() < everything.len());

    // Near a thing: it, and what is so many links from it.
    let near = |steps: u64| by(json!({ "near": "svc-day-surgery", "steps": steps }));
    let (alone, one, two) = (near(0), near(1), near(2));
    assert_eq!(alone, ids(&["svc-day-surgery"]));
    assert!(one.len() > 1 && two.len() > one.len() && two.is_superset(&one));
}

#[test]
fn a_class_stands_for_every_kind_of_it() {
    let bench = worked_on("selecting-kinds-of");
    let clinic = json!({ "do": "add-class", "name": "WalkIn", "package": "Operations",
                         "extends": ["Service"] });
    change(&bench, SCHEMA, clinic);
    let walk_in = json!({ "do": "add-element", "id": "svc-walk-in", "class": "WalkIn",
                          "properties": { "name": ["Walk-in clinic"] } });
    change(&bench, MODEL, walk_in);
    let services = json!({ "form": { "classes": ["Service"] } });
    let kept = listed(&bench, services, json!({ "variant": EVENING }));
    assert!(kept.contains("svc-walk-in"), "{kept:?}");
    assert_eq!(kept.len(), 4);
    // A schema's classes are selected the same way.
    let ask = json!({ "target": SCHEMA, "variant": EVENING, "view": "class-map",
                      "select": { "form": { "classes": ["Service"] } } });
    assert_eq!(call(&bench, Command::View, ask)["selected"]["kept"], 2);
}

#[test]
fn every_view_of_the_catalogue_shows_a_selection() {
    let bench = Bench::open(&copy("selecting-views")).unwrap();
    let starts = [
        (MODEL, "svc-day-surgery", "Operations"),
        (SCHEMA, "Service", "Operations"),
    ];
    for (target, focus, package) in starts {
        let select = json!({ "form": { "packages": [package] } });
        let everything = json!({ "target": target, "view": "table", "select": select });
        let kept = count(&call(&bench, Command::View, everything)["selected"]["kept"]);
        assert!(kept > 1, "{target}: {kept}");
        let catalogue = call(&bench, Command::Views, json!({ "target": target }));
        for view in list(&catalogue["views"]) {
            if view["of_a_query"] == true {
                continue;
            }
            let name = view["name"].as_str().unwrap();
            let ask = json!({ "target": target, "view": name, "focus": focus,
                              "select": select });
            let shown = call(&bench, Command::View, ask);
            assert_eq!(shown["selected"]["kept"], kept, "{target} {name}");
            if shown["kind"] == "picture" {
                let things = count(&shown["things"]);
                assert!(things <= kept, "{target} {name} draws {things} of {kept}");
            }
        }
    }
}

#[test]
fn a_picture_shows_a_selection_in_its_setting_when_asked() {
    let bench = Bench::open(&copy("selecting-setting")).unwrap();
    let services = json!({ "form": { "classes": ["Service"] } });
    let alone = view_of(&bench, "flow", services.clone(), json!({}));
    assert_eq!((count(&alone["things"]), count(&alone["links"])), (2, 0));

    let around = view_of(&bench, "flow", services.clone(), json!({ "around": 1 }));
    let more = count(&around["selected"]["around"]);
    assert!(more > 0);
    assert_eq!(around["selected"]["kept"], 2);
    assert_eq!(count(&around["things"]), 2 + more);
    assert!(
        count(&around["links"]) >= more,
        "each of them is linked to a thing kept"
    );

    // The setting is a picture's: words and tables are of what was kept.
    assert_eq!(
        listed(&bench, services, json!({ "around": 1 })),
        ids(&SERVICES)
    );
}

#[test]
fn a_selection_of_a_variant_is_compared_as_everything_is() {
    let bench = worked_on("selecting-compared");
    let gone = json!({ "do": "remove-element", "id": "svc-prescriptions" });
    change(&bench, MODEL, gone);
    let compared = json!({ "variant": EVENING, "against": "common" });
    let changes = |shown: &Value| -> Vec<(String, String)> {
        list(&shown["versions"]["against"]["changes"])
            .iter()
            .map(|thing| {
                let said = |key: &str| thing[key].as_str().unwrap().to_string();
                (said("name"), said("change"))
            })
            .collect()
    };

    // Of the services: one added, one removed, and the removed one is drawn in.
    let services = json!({ "form": { "classes": ["Service"] } });
    let flow = view_of(&bench, "flow", services.clone(), compared.clone());
    let expected = [
        ("Evening clinic", "added"),
        ("Repeat prescriptions", "removed"),
    ]
    .map(|(name, change)| (name.to_string(), change.to_string()));
    assert_eq!(changes(&flow), expected);
    assert_eq!(flow["selected"]["kept"], 2);
    assert_eq!(flow["things"], 3, "what was removed is drawn in");
    let text = view_of(&bench, "text", services, compared.clone());
    let told: Vec<&Value> = list(&text["sections"])
        .iter()
        .flat_map(|section| list(&section["things"]))
        .collect();
    assert_eq!(told.len(), 3);

    // Of the risks, nothing changed: what differs elsewhere is no part of this view. What was
    // linked to the service that went has changed, and is not a risk.
    let risks = json!({ "form": { "classes": ["Risk"] } });
    let flow = view_of(&bench, "flow", risks.clone(), compared.clone());
    assert!(
        changes(&flow).iter().all(|(_, change)| change == "changed"),
        "{flow}"
    );
    let everything = call(
        &bench,
        Command::View,
        json!({ "target": MODEL, "view": "flow", "variant": EVENING, "against": "common" }),
    );
    assert!(changes(&everything).len() > changes(&flow).len());
}

#[test]
fn rows_lists_what_a_query_answers() {
    let bench = Bench::open(&copy("selecting-rows")).unwrap();
    let query = "SELECT ?name ?e WHERE { ?e a default:Service ; default:name ?name } \
                 ORDER BY ?name";
    let rows = view_of(&bench, "rows", json!({ "query": query }), json!({}));
    assert_eq!(rows["kind"], "tables");
    let table = &list(&rows["tables"])[0];
    assert_eq!(
        table["columns"],
        json!(["name"]),
        "the thing first, then the rest"
    );
    let named: Vec<&str> = list(&table["rows"])
        .iter()
        .map(|row| row["name"].as_str().unwrap())
        .collect();
    assert_eq!(named, ["Daytime surgery", "Repeat prescriptions"]);
    assert!(list(&table["rows"]).iter().all(|row| {
        let id = row["id"].as_str().unwrap();
        SERVICES.iter().any(|service| id.ends_with(service))
    }));

    // It is a view of a query and of nothing else, and the catalogue says so.
    let catalogue = call(&bench, Command::Views, json!({ "target": MODEL }));
    let of_a_query: Vec<&Value> = list(&catalogue["views"])
        .iter()
        .filter(|view| view["of_a_query"] == true)
        .collect();
    assert_eq!(of_a_query.len(), 1);
    assert_eq!(of_a_query[0]["name"], "rows");
    for select in [Value::Null, json!({ "form": {} })] {
        let ask = json!({ "target": MODEL, "view": "rows", "select": select });
        let refused = bench.call(PERSON, Command::View, &ask).unwrap_err();
        assert_eq!(refused.kind(), ErrorKind::Invalid, "{refused}");
    }
}

#[test]
fn a_selection_that_cannot_be_what_was_meant_says_so() {
    let bench = Bench::open(&copy("selecting-wrong")).unwrap();
    let refused = |select: Value| {
        let ask = json!({ "target": MODEL, "view": "flow", "select": select });
        bench.call(PERSON, Command::View, &ask).unwrap_err()
    };
    let ask = refused(json!({ "query": "ASK { ?e a default:Service }" }));
    assert_eq!(ask.kind(), ErrorKind::Invalid);
    assert!(ask.to_string().contains("SELECT"), "{ask}");
    assert_eq!(
        refused(json!({ "query": "SELECT nonsense" })).kind(),
        ErrorKind::Invalid
    );
    let viewpoint = refused(json!({ "viewpoint": "no-such" }));
    assert_eq!(viewpoint.kind(), ErrorKind::NotFound);
    assert!(
        viewpoint.to_string().contains("phase-operations"),
        "{viewpoint}"
    );
    let near = refused(json!({ "form": { "near": "nobody" } }));
    assert_eq!(near.kind(), ErrorKind::NotFound);
    assert_eq!(
        refused(json!({ "sparql": "SELECT ?e" })).kind(),
        ErrorKind::Invalid
    );

    // A name that nothing answers to keeps nothing, and the answer warns of it.
    let warned = |select: Value| {
        let shown = view_of(&bench, "flow", select, json!({}));
        assert_eq!(shown["selected"]["kept"], 0, "{shown}");
        list(&shown["selected"]["warnings"])
            .iter()
            .map(|warning| warning.as_str().unwrap().to_string())
            .collect::<Vec<_>>()
            .join(" ")
    };
    assert!(warned(json!({ "form": { "classes": ["Servce"] } })).contains("`Servce`"));
    assert!(warned(json!({ "form": { "packages": ["Operatons"] } })).contains("`Operatons`"));
    assert!(warned(json!({ "form": { "has": [{ "link": "ownedBuy" }] } })).contains("`ownedBuy`"));
    let misspelt = warned(json!({ "query": "SELECT ?e WHERE { ?e a default:Servce }" }));
    assert!(misspelt.contains("default:Service"), "{misspelt}");
    let not_things = json!({ "query": "SELECT ?n WHERE { ?e default:name ?n }" });
    assert!(warned(not_things).contains("is a thing of"));
}

#[test]
fn what_can_be_selected_is_listed() {
    let project = copy("selecting-offered");
    let before = files(&project);
    let bench = Bench::open(&project).unwrap();
    let offered = call(&bench, Command::Selectable, json!({ "target": MODEL }));
    assert_eq!(offered["things"], 25);
    let has = |list_of: &str, name: &str| list(&offered[list_of]).contains(&json!(name));
    assert!(has("packages", "Operations") && has("links", "ownedBy"));
    let classes = list(&offered["classes"]);
    assert!(classes.contains(&json!({ "name": "Service", "package": "Operations" })));
    assert_eq!(list(&offered["viewpoints"]).len(), 7);

    // Whatever is offered can be asked for, and keeps something or says nothing is wrong.
    for viewpoint in list(&offered["viewpoints"]) {
        let select = json!({ "viewpoint": viewpoint["id"] });
        let shown = view_of(&bench, "table", select, json!({}));
        assert_eq!(shown["selected"]["kept"], viewpoint["things"]);
    }
    let of_schema = call(&bench, Command::Selectable, json!({ "target": SCHEMA }));
    assert!(count(&of_schema["things"]) > 0 && !list(&of_schema["viewpoints"]).is_empty());

    // Asking what can be selected, and selecting it, writes nothing.
    assert!(
        files(&project) == before,
        "a selection wrote to the project"
    );
}
