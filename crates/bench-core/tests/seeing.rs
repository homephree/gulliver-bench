//! Changing and seeing (DESIGN.md §4.3, §4.7, §5.5): whatever a person is offered to change can be
//! changed, and once it is, every way of looking says so: the thing itself, the text, the table,
//! the pictures, the marks in the list, the list of changes and the comparison with common.

use bench_core::{Bench, Command};
use serde_json::{Value, json};

mod common;
use common::{PERSON, copy, files};

const MODEL: &str = "model:@corner-clinic";
const SCHEMA: &str = "schema:@phase";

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

fn text(value: &Value) -> &str {
    value
        .as_str()
        .unwrap_or_else(|| panic!("not text: {value}"))
}

/// Every element of the model, as `contents` lists it in one version.
fn elements(bench: &Bench, variant: &str) -> Vec<Value> {
    let contents = call(
        bench,
        Command::Contents,
        json!({ "target": MODEL, "variant": variant }),
    );
    let packages = list(&contents["packages"]).iter();
    packages
        .flat_map(|package| list(&package["things"]).clone())
        .collect()
}

/// Makes one change to a target, in `draft` once there is one and looking at common until then,
/// and says that the check found nothing new wrong.
fn change(bench: &Bench, target: &str, change: Value) {
    let variants = call(bench, Command::Variants, Value::Null);
    let begun = list(&variants["variants"])
        .iter()
        .any(|variant| variant["name"] == "draft");
    let variant = if begun { "draft" } else { "common" };
    let ask = json!({ "target": target, "variant": variant, "change": change });
    let changed = call(bench, Command::Change, ask);
    assert_eq!(changed["broke"], json!([]), "{changed}");
}

/// One edit a test made: a value set, or a link made.
struct Edit {
    /// The last part of the element's id.
    element: String,
    property: String,
    /// The value set, or the last part of the id linked to.
    value: String,
    link: bool,
}

/// Sets every property each element is offered, and links it by every link it is offered to an
/// element of the class the link holds. Gives back what was done.
fn edit_everything(bench: &Bench) -> Vec<Edit> {
    let all = elements(bench, "common");
    let mut edits = Vec::new();
    for element in &all {
        let short = text(&element["short"]);
        let ask = json!({ "target": MODEL, "id": short });
        let offers = call(bench, Command::Offers, ask.clone());
        let now = call(bench, Command::Thing, ask);
        for property in list(&offers["properties"]) {
            let name = text(&property["name"]);
            if property["link"] == false {
                let value = format!("Edited {name} of {short}");
                let set = json!({ "do": "set-property", "id": short, "property": name,
                                  "values": [value] });
                change(bench, MODEL, set);
                edits.push(Edit {
                    element: short.into(),
                    property: name.into(),
                    value,
                    link: false,
                });
                continue;
            }
            let linked = |other: &str| {
                let same =
                    |link: &&Value| link["name"] == name && text(&link["id"]).ends_with(other);
                list(&now["out"]).iter().any(|link| same(&link))
            };
            let fits = |other: &&Value| {
                let other_short = text(&other["short"]);
                other["class"] == property["holds"] && other_short != short && !linked(other_short)
            };
            if let Some(other) = all.iter().find(fits) {
                let to = text(&other["short"]);
                let link = json!({ "do": "link", "source": short, "property": name, "target": to });
                change(bench, MODEL, link);
                edits.push(Edit {
                    element: short.into(),
                    property: name.into(),
                    value: to.into(),
                    link: true,
                });
            }
        }
    }
    edits
}

#[test]
fn every_property_an_element_is_offered_can_be_set_and_is_seen_everywhere() {
    let project = copy("see-every-property");
    let bench = Bench::open(&project).unwrap();
    let (before, untouched) = (elements(&bench, "common"), files(&project));
    let edits = edit_everything(&bench);

    // All of it is the person's own changes to `draft`; nothing that was there is touched.
    let written = files(&project);
    let own = format!("changes/{PERSON}/draft/");
    for (path, said) in &written {
        match untouched.get(path) {
            Some(was) => assert_eq!(said, was, "{path} was changed"),
            None => assert!(path.starts_with(&own), "{path} was written"),
        }
    }
    assert_eq!(
        written.len(),
        untouched.len() + edits.len() + 1,
        "a file for each, and the variant's"
    );
    let (values, links): (Vec<&Edit>, Vec<&Edit>) = edits.iter().partition(|edit| !edit.link);
    assert!(
        values.len() >= 2 * before.len(),
        "each element has at least a name and a description"
    );
    assert!(links.len() > 10, "{} links made", links.len());

    // The thing itself says each.
    for edit in &edits {
        let ask = json!({ "target": MODEL, "variant": "draft", "id": edit.element });
        let thing = call(&bench, Command::Thing, ask);
        let said = if edit.link {
            let same = |link: &&Value| {
                link["name"] == edit.property.as_str() && text(&link["id"]).ends_with(&edit.value)
            };
            list(&thing["out"]).iter().any(|link| same(&link))
        } else {
            let same = |held: &&Value| {
                held["name"] == edit.property.as_str() && held["value"] == edit.value.as_str()
            };
            list(&thing["properties"]).iter().any(|held| same(&held))
        };
        assert!(
            said,
            "`thing` does not show {} of {}",
            edit.property, edit.element
        );
    }

    // The text and the table say every value.
    for view in ["text", "table"] {
        let ask = json!({ "target": MODEL, "variant": "draft", "view": view });
        let shown = call(&bench, Command::View, ask).to_string();
        for edit in &values {
            assert!(
                shown.contains(&edit.value),
                "the {view} does not show `{}`",
                edit.value
            );
        }
    }

    // A picture that lists properties says the names, and compared with common it marks every
    // element as changed and every link made as added.
    let ask = json!({ "target": MODEL, "variant": "draft", "view": "flow", "against": "common" });
    let picture = call(&bench, Command::View, ask);
    let svg = text(&picture["svg"]);
    assert_eq!(svg.matches("class=\"box changed\"").count(), before.len());
    assert_eq!(svg.matches("class=\"link added\"").count(), links.len());
    assert_eq!(svg.matches("removed\"").count(), 0);

    // The list marks every element as changed.
    let after = elements(&bench, "draft");
    assert_eq!(after.len(), before.len());
    assert!(after.iter().all(|element| element["change"] == "changed"));

    // The changes are listed, one for each edit, all the person's own.
    let changes = call(&bench, Command::Changes, json!({ "variant": "draft" }));
    assert_eq!(list(&changes["changes"]).len(), edits.len());
    assert!(
        list(&changes["changes"])
            .iter()
            .all(|change| change["mine"] == true)
    );
    assert_eq!(changes["failures"], json!([]));

    // The comparison lists every edit, and nothing that was not made.
    let compared = call(&bench, Command::Compare, json!({ "to": "draft" }));
    assert_eq!(list(&compared["targets"]).len(), 1);
    let things = list(&compared["targets"][0]["things"]);
    assert!(things.iter().all(|thing| thing["change"] == "changed"));
    let details: usize = things
        .iter()
        .map(|thing| list(&thing["details"]).len())
        .sum();
    assert_eq!(details, edits.len());
    for edit in &edits {
        let thing = things
            .iter()
            .find(|thing| text(&thing["id"]).ends_with(&format!("#{}", edit.element)));
        let details =
            list(&thing.unwrap_or_else(|| panic!("{} is not compared", edit.element))["details"]);
        let detail = details
            .iter()
            .find(|detail| detail["name"] == edit.property.as_str());
        let detail = detail
            .unwrap_or_else(|| panic!("{} of {} is not compared", edit.property, edit.element));
        let after: Vec<&str> = list(&detail["after"]).iter().map(text).collect();
        assert!(after.contains(&edit.value.as_str()), "{detail}");
        assert!(
            !list(&detail["before"])
                .iter()
                .any(|was| was == edit.value.as_str()),
            "{detail}"
        );
    }
}

/// Returns what a view shows, as text to look for words in: its answer without the account of
/// which versions it is of, where what differs is listed whether or not the view shows it.
fn shows(mut view: Value) -> String {
    view.as_object_mut().unwrap().remove("versions");
    view.to_string()
}

#[test]
fn a_change_is_seen_in_every_view_there_is() {
    let bench = Bench::open(&copy("see-every-view")).unwrap();
    let renamed = json!({ "do": "set-property", "id": "svc-day-surgery", "property": "name",
                          "values": ["Daytime clinic"] });
    change(&bench, MODEL, renamed);
    change(
        &bench,
        MODEL,
        json!({ "do": "remove-element", "id": "staff-nurses" }),
    );
    let views = call(&bench, Command::Views, json!({ "target": MODEL }));
    // A view of what a query answers is of a selection only: `selecting.rs` tries it.
    let all: Vec<&Value> = list(&views["views"])
        .iter()
        .filter(|view| view["of_a_query"] == false)
        .collect();
    assert!(all.len() >= 9, "{} views", all.len());
    let compared = call(
        &bench,
        Command::Compare,
        json!({ "to": "draft", "target": MODEL }),
    );
    let listed = compared["targets"][0]["things"].clone();
    // One was renamed, one removed, and what linked to the one removed has changed with it.
    let became = |id: &str| {
        let mut things = list(&listed).iter();
        let found = things.find(|thing| text(&thing["id"]).ends_with(id));
        found.map(|thing| text(&thing["change"]).to_string())
    };
    assert_eq!(became("svc-day-surgery").as_deref(), Some("changed"));
    assert_eq!(became("staff-nurses").as_deref(), Some("removed"));
    for view in all {
        let name = text(&view["name"]);
        // A view that starts from one thing starts from the one that was renamed.
        let shown = |variant: &str| {
            let ask = json!({ "target": MODEL, "variant": variant, "view": name,
                              "focus": "svc-day-surgery" });
            call(&bench, Command::View, ask)
        };
        let (variant, common) = (shown("draft"), shown("common"));
        // Every view says which versions it is of, and lists what differs as `compare` does:
        // nobody has to work out, or remember, what they are looking at.
        let versions = &variant["versions"];
        assert_eq!(versions["variant"], "draft", "{name}");
        assert_eq!(versions["against"]["variant"], "common", "{name}");
        let marking = if name == "changes" { "full" } else { "signs" };
        assert_eq!(versions["against"]["marking"], marking, "{name}");
        assert_eq!(versions["against"]["changes"], listed, "{name}");
        assert_eq!(common["versions"]["variant"], "common", "{name}");
        // Common is set beside nothing, but for the view that is only of changes.
        assert_eq!(common["versions"]["against"].is_null(), name != "changes");
        let (variant, common) = (shows(variant), shows(common));
        if view["form"] == "grid" {
            // The matrix counts links between classes and names no element: with the nurses
            // gone, fewer things are performed and operated by Staff.
            assert_ne!(
                variant, common,
                "`{name}` is the same with the nurses removed"
            );
            continue;
        }
        if name == "changes" {
            // The view of what differs says both: what is, and what was and is gone.
            for said in ["Daytime clinic", "Daytime surgery", "Practice nurses"] {
                assert!(variant.contains(said), "`{name}` does not show `{said}`");
            }
            assert!(!common.contains("Daytime"), "common differs from itself");
            continue;
        }
        assert!(
            variant.contains("Daytime clinic"),
            "`{name}` does not show the new name"
        );
        assert!(
            !variant.contains("Daytime surgery"),
            "`{name}` still shows the old name"
        );
        assert!(
            !variant.contains("Practice nurses"),
            "`{name}` still shows what was removed"
        );
        // Common, looked at the same way, is as it was.
        assert!(
            common.contains("Daytime surgery") && !common.contains("Daytime clinic"),
            "{name}"
        );
    }
}

#[test]
fn what_is_added_and_what_is_removed_are_seen_and_found() {
    let bench = Bench::open(&copy("see-added-removed")).unwrap();
    let evening = json!({ "do": "add-element", "id": "svc-evening", "class": "Service",
                          "properties": { "name": ["Evening clinic"] } });
    change(&bench, MODEL, evening);
    let serves = json!({ "do": "link", "source": "svc-evening", "property": "serves",
                         "target": "pop-working-adults" });
    change(&bench, MODEL, serves);
    change(
        &bench,
        MODEL,
        json!({ "do": "remove-element", "id": "staff-nurses" }),
    );

    let after = elements(&bench, "draft");
    let marked = |short: &str| {
        let found = after.iter().find(|element| element["short"] == short);
        found.map(|element| element["change"].clone())
    };
    assert_eq!(marked("svc-evening"), Some(json!("added")));
    assert_eq!(
        marked("staff-nurses"),
        None,
        "what was removed is not in the list"
    );
    let found = call(
        &bench,
        Command::Find,
        json!({ "text": "evening clinic", "variant": "draft" }),
    );
    assert_eq!(list(&found["hits"]).len(), 1);
    let found = call(&bench, Command::Find, json!({ "text": "evening clinic" }));
    assert_eq!(list(&found["hits"]).len(), 0, "common has no such thing");
    for view in ["text", "table", "flow"] {
        let ask = json!({ "target": MODEL, "variant": "draft", "view": view });
        let shown = shows(call(&bench, Command::View, ask));
        assert!(
            shown.contains("Evening clinic") && !shown.contains("Practice nurses"),
            "{view}"
        );
    }
    // What was removed can be put back, and `offers` says so.
    let offers = call(
        &bench,
        Command::Offers,
        json!({ "target": MODEL, "variant": "draft" }),
    );
    assert_eq!(offers["removed"], json!(["staff-nurses"]));
    // Undo takes back the last change, and the views follow.
    call(&bench, Command::Undo, json!({ "variant": "draft" }));
    let ask = json!({ "target": MODEL, "variant": "draft" });
    assert!(
        call(&bench, Command::View, ask)
            .to_string()
            .contains("Practice nurses")
    );
}

#[test]
fn a_change_to_a_schema_is_seen_in_its_views_and_its_comparison() {
    let bench = Bench::open(&copy("see-schema")).unwrap();
    change(
        &bench,
        SCHEMA,
        json!({ "do": "add-class", "name": "Clinic" }),
    );
    let opens =
        json!({ "do": "add-property", "class": "Clinic", "name": "opens", "range": "string" });
    change(&bench, SCHEMA, opens);
    for view in ["text", "table"] {
        let ask = json!({ "target": SCHEMA, "variant": "draft", "view": view });
        let shown = call(&bench, Command::View, ask).to_string();
        assert!(
            shown.contains("Clinic") && shown.contains("opens"),
            "{view}"
        );
    }
    let views = call(&bench, Command::Views, json!({ "target": SCHEMA }));
    let pictures = list(&views["views"])
        .iter()
        .filter(|view| view["form"] == "picture");
    let whole: Vec<&str> = pictures
        .filter(|view| view["focus"] != true)
        .map(|view| text(&view["name"]))
        .collect();
    assert!(!whole.is_empty());
    let ask =
        json!({ "target": SCHEMA, "variant": "draft", "view": whole[0], "against": "common" });
    let picture = call(&bench, Command::View, ask);
    assert_eq!(
        text(&picture["svg"]).matches("class=\"box added\"").count(),
        1,
        "{}",
        whole[0]
    );
    let compared = call(
        &bench,
        Command::Compare,
        json!({ "to": "draft", "target": SCHEMA }),
    );
    let things = list(&compared["targets"][0]["things"]);
    assert_eq!(things.len(), 1);
    assert_eq!(
        (text(&things[0]["name"]), text(&things[0]["change"])),
        ("Clinic", "added")
    );
    // The new class is offered to a model at once.
    let offers = call(
        &bench,
        Command::Offers,
        json!({ "target": MODEL, "variant": "draft" }),
    );
    assert!(
        list(&offers["classes"])
            .iter()
            .any(|class| class["name"] == "Clinic")
    );
}
