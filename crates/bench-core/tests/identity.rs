//! What an element is: its class and its id can be changed, the bench proposes an id, and an id
//! two variants both give a new element is said. An element renamed is still one element.

use bench_core::{Bench, Command, Error};
use serde_json::{Value, json};

mod common;
use common::{PERSON, copy, files};

const MODEL: &str = "model:@corner-clinic";
/// The variant each person works in.
const DRAFT: &str = "work";
/// A second person on the project.
const BEN: &str = "ben";

fn call(bench: &Bench, person: &str, command: Command, arguments: Value) -> Value {
    bench
        .call(person, command, &arguments)
        .unwrap_or_else(|problem| panic!("{command}: {problem}"))
}

/// Makes one change to the model in a person's draft, and answers what `change` did.
fn change(bench: &Bench, person: &str, change: Value) -> Value {
    let ask = json!({ "target": MODEL, "variant": DRAFT, "change": change });
    call(bench, person, Command::Change, ask)
}

/// Asks for a change that is to be refused, and answers why it was.
fn refused(bench: &Bench, change: Value) -> String {
    let ask = json!({ "target": MODEL, "variant": DRAFT, "change": change });
    match bench.call(PERSON, Command::Change, &ask).unwrap_err() {
        Error::Invalid(why) => why,
        other => panic!("refused as something else: {other}"),
    }
}

/// Opens a copy of the example, with a variant begun for each of the two people.
fn opened(name: &str) -> (Bench, std::path::PathBuf) {
    let project = copy(name);
    let bench = Bench::open(&project).unwrap();
    for person in [PERSON, BEN] {
        let ask = json!({ "name": DRAFT, "about": "Work in hand." });
        call(&bench, person, Command::NewVariant, ask);
    }
    (bench, project)
}

fn thing(bench: &Bench, id: &str) -> Value {
    let ask = json!({ "target": MODEL, "variant": DRAFT, "id": id });
    call(bench, PERSON, Command::Thing, ask)
}

/// The short ids at the other ends of a thing's links, with each link's name, in order.
fn ends(links: &Value) -> Vec<(String, String)> {
    let end = |link: &Value| {
        let id = link["id"].as_str().unwrap();
        let name = link["name"].as_str().unwrap();
        (name.to_string(), id.rsplit('#').next().unwrap().to_string())
    };
    let mut ends: Vec<_> = links.as_array().unwrap().iter().map(end).collect();
    ends.sort();
    ends
}

/// How the draft differs from common: each thing's short id, what became of it, and what of it
/// differs.
fn differs(bench: &Bench) -> Vec<(String, String, Vec<String>)> {
    let ask = json!({ "to": DRAFT, "target": MODEL });
    let compared = call(bench, PERSON, Command::Compare, ask);
    let things = compared["targets"][0]["things"].as_array().unwrap();
    let one = |thing: &Value| {
        let id = thing["id"].as_str().unwrap().rsplit('#').next().unwrap();
        let details = thing["details"].as_array().unwrap().iter();
        (
            id.to_string(),
            thing["change"].as_str().unwrap().to_string(),
            details
                .map(|detail| detail["what"].as_str().unwrap().to_string())
                .collect(),
        )
    };
    things.iter().map(one).collect()
}

fn suggested(bench: &Bench, person: &str, class: &str, name: &str) -> String {
    let ask = json!({ "target": MODEL, "variant": DRAFT, "class": class, "name": name });
    let suggested = call(bench, person, Command::SuggestId, ask);
    suggested["id"].as_str().unwrap().to_string()
}

#[test]
fn an_element_changes_class_and_keeps_what_it_says() {
    let (bench, _) = opened("identity-class");
    change(
        &bench,
        PERSON,
        json!({ "do": "set-property", "id": "proc-consult",
                                   "property": "description", "values": ["Ten minutes."] }),
    );
    let before = thing(&bench, "proc-consult");
    let done = change(
        &bench,
        PERSON,
        json!({ "do": "change-class", "id": "proc-consult",
                                              "class": "Service" }),
    );
    assert_eq!(done["what"], "makes `proc-consult` a Service");

    let after = thing(&bench, "proc-consult");
    assert_eq!(after["class"]["name"], "Service");
    assert_eq!(after["properties"].as_array().unwrap().len(), 2);
    assert_eq!(ends(&after["out"]), ends(&before["out"]));
    assert_eq!(ends(&after["in"]), ends(&before["in"]));

    // Its id is then proposed as its new class writes ids, not as the class it was does.
    let ask = json!({ "target": MODEL, "variant": DRAFT, "class": "Service",
                      "name": "Consultation", "renaming": "proc-consult" });
    assert_eq!(
        call(&bench, PERSON, Command::SuggestId, ask)["id"],
        "svc-consultation"
    );
    // A change made after it writes the class it now has, and it stays of one class.
    change(
        &bench,
        PERSON,
        json!({ "do": "set-property", "id": "proc-consult",
                                   "property": "name", "values": ["Seeing a patient"] }),
    );
    assert_eq!(thing(&bench, "proc-consult")["class"]["name"], "Service");
    let differing = differs(&bench);
    let whats = vec![
        "name".to_string(),
        "class".to_string(),
        "property".to_string(),
    ];
    assert_eq!(
        differing,
        [("proc-consult".to_string(), "changed".to_string(), whats)]
    );

    // Compacted, it says the same.
    call(
        &bench,
        PERSON,
        Command::Compact,
        json!({ "variant": DRAFT }),
    );
    assert_eq!(differs(&bench), differing);

    let again = json!({ "do": "change-class", "id": "proc-consult", "class": "Service" });
    assert!(refused(&bench, again).contains("already a Service"));
}

#[test]
fn a_renamed_element_is_one_element() {
    let (bench, _) = opened("identity-rename");
    let before = thing(&bench, "svc-day-surgery");
    let done = change(
        &bench,
        PERSON,
        json!({ "do": "rename", "id": "svc-day-surgery",
                                              "to": "svc-daytime" }),
    );
    assert!(done["added"].as_str().unwrap().ends_with("#svc-daytime"));
    assert_eq!(done["removed"], "svc-day-surgery");
    assert_eq!(done["broke"], json!([]), "a rename breaks nothing");

    // Everything it said and every link with it goes with it.
    let after = thing(&bench, "svc-daytime");
    assert_eq!(after["name"], before["name"]);
    assert_eq!(
        after["properties"].as_array().unwrap().len(),
        before["properties"].as_array().unwrap().len()
    );
    assert_eq!(ends(&after["out"]), ends(&before["out"]));
    assert_eq!(ends(&after["in"]), ends(&before["in"]));
    assert!(!ends(&after["in"]).is_empty(), "the test needs links to it");

    // The comparison has one thing, whose id changed: not one removed, one added, and every
    // element that links to it changed.
    let one = [(
        "svc-daytime".to_string(),
        "changed".to_string(),
        vec!["id".to_string()],
    )];
    assert_eq!(differs(&bench), one);

    // Renamed again, it is still the one thing, from the id common has.
    change(
        &bench,
        PERSON,
        json!({ "do": "rename", "id": "svc-daytime", "to": "svc-days" }),
    );
    let twice = [(
        "svc-days".to_string(),
        "changed".to_string(),
        vec!["id".to_string()],
    )];
    assert_eq!(differs(&bench), twice);

    // The id it had is not counted among those its class writes: one is proposed as before.
    assert_eq!(suggested(&bench, PERSON, "Service", "Night"), "svc-night");

    // Compacted, the files still say what it was.
    call(
        &bench,
        PERSON,
        Command::Compact,
        json!({ "variant": DRAFT }),
    );
    assert_eq!(differs(&bench), twice);
}

#[test]
fn an_id_that_is_taken_or_is_not_an_id_is_refused() {
    let (bench, _) = opened("identity-refused");
    let rename = |to: &str| json!({ "do": "rename", "id": "svc-day-surgery", "to": to });
    assert!(refused(&bench, rename("svc-prescriptions")).contains("already has an element"));
    assert!(refused(&bench, rename("day surgery")).contains("cannot be an element's id"));
    assert!(refused(&bench, rename("svc-day-surgery")).contains("is its id already"));

    // An id an element had before it was removed is not given to another.
    change(
        &bench,
        PERSON,
        json!({ "do": "remove-element", "id": "proc-consult" }),
    );
    let add = json!({ "do": "add-element", "id": "proc-consult", "class": "Process",
                      "properties": {} });
    let why = refused(&bench, add);
    assert!(why.contains("had one that was removed"), "{why}");
}

#[test]
fn an_id_is_proposed_as_the_model_writes_its_own() {
    let (bench, project) = opened("identity-suggest");
    // The model's services begin `svc-`, and the name follows as an id is written.
    let before = files(&project);
    let id = suggested(&bench, PERSON, "Service", "Evening clinic (late)");
    assert_eq!(id, "svc-evening-clinic-late");
    assert_eq!(files(&project), before, "proposing an id writes nothing");
    // One that is taken is numbered, and so is one with no name.
    assert_eq!(
        suggested(&bench, PERSON, "Service", "Day surgery"),
        "svc-day-surgery-2"
    );
    assert_eq!(suggested(&bench, PERSON, "Service", ""), "svc-1");
    // An element to be renamed may keep the id it has.
    let ask = json!({ "target": MODEL, "variant": DRAFT, "class": "Service",
                      "name": "Day surgery", "renaming": "svc-day-surgery" });
    assert_eq!(
        call(&bench, PERSON, Command::SuggestId, ask)["id"],
        "svc-day-surgery"
    );
    // A class the model has no element of begins with its own name.
    assert_eq!(
        suggested(&bench, PERSON, "Programme", "Home first"),
        "programme-home-first"
    );

    // What is proposed can be added as it is, and is then not proposed again.
    change(
        &bench,
        PERSON,
        json!({ "do": "add-element", "id": id, "class": "Service",
                                   "properties": { "name": ["Evening clinic (late)"] } }),
    );
    let next = suggested(&bench, PERSON, "Service", "Evening clinic (late)");
    assert_eq!(next, "svc-evening-clinic-late-2");
}

#[test]
fn an_id_another_variant_has_given_is_said_and_not_proposed() {
    let (bench, _) = opened("identity-elsewhere");
    let late = |name: &str| {
        json!({ "do": "add-element", "id": "svc-late", "class": "Service",
                                     "properties": { "name": [name] } })
    };
    // Ben adds an element and shares it as a variant.
    change(&bench, BEN, late("Late clinic"));
    let ask = json!({ "variant": DRAFT, "name": "evenings", "about": "Opening late." });
    call(&bench, BEN, Command::Share, ask);

    // The id is not proposed to anyone who can read that variant.
    assert_eq!(suggested(&bench, PERSON, "Service", "Late"), "svc-late-2");
    // Giving it all the same is allowed, and says where else it is.
    let done = change(&bench, PERSON, late("Late surgery"));
    assert_eq!(done["elsewhere"], json!(["evenings"]));
    // One nobody else has given says nothing.
    let other = change(
        &bench,
        PERSON,
        json!({ "do": "rename", "id": "svc-late",
                                               "to": "svc-late-surgery" }),
    );
    assert_eq!(other["elsewhere"], json!([]));

    // Two people who each give a new element the same id in one shared variant cannot see each
    // other's until one shares: the second to share is told theirs would overrule the first's.
    let night = |person: &str, name: &str| {
        let add = json!({ "do": "add-element", "id": "svc-night", "class": "Service",
                          "properties": { "name": [name] } });
        let ask = json!({ "target": MODEL, "variant": "evenings", "change": add });
        call(&bench, person, Command::Change, ask);
    };
    night(BEN, "Night clinic");
    night(PERSON, "Night surgery");
    call(
        &bench,
        BEN,
        Command::Share,
        json!({ "variant": "evenings" }),
    );
    let shared = call(
        &bench,
        PERSON,
        Command::Share,
        json!({ "variant": "evenings" }),
    );
    assert_eq!(shared["written"], false);
    let overruled = shared["overrules"].as_array().unwrap();
    assert!(
        overruled.iter().any(
            |overrule| overrule["id"].as_str().unwrap().ends_with("#svc-night")
                && overrule["by"] == json!([BEN])
        ),
        "{overruled:?}"
    );
}
