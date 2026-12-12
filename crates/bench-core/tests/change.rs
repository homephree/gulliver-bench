//! B2, change (DESIGN.md §12): my changes, the default variant, a new variant, the operations,
//! undo and the check. A model and a schema are changed without touching common, and each
//! operation gives the same file every time.

mod common;

use bench_core::{Bench, Command, Error};
use common::{PERSON, copy, demo, files};
use serde_json::{Value, json};
use std::path::Path;

const MODEL: &str = "model:@corner-clinic";
const SCHEMA: &str = "schema:@phase";

/// A copy of Corner Clinic, open, for one test to change.
struct Clinic {
    folder: std::path::PathBuf,
    bench: Bench,
}

impl Clinic {
    fn open(name: &str) -> Clinic {
        let folder = copy(name);
        let bench = Bench::open(&folder).unwrap();
        Clinic { folder, bench }
    }

    fn call(&self, command: Command, arguments: Value) -> Result<Value, Error> {
        self.bench.call(PERSON, command, &arguments)
    }

    /// Makes a change to a target in a variant, and returns what `change` answers.
    fn change(&self, target: &str, variant: &str, change: Value) -> Result<Value, Error> {
        let arguments = json!({ "target": target, "variant": variant, "change": change });
        self.call(Command::Change, arguments)
    }

    /// Makes a change to the model in `draft` that must be made.
    fn model(&self, change: Value) -> Value {
        self.change(MODEL, "draft", change.clone())
            .unwrap_or_else(|problem| panic!("{change}: {problem}"))
    }

    /// Makes a change to the schema in `draft` that must be made.
    fn schema(&self, change: Value) -> Value {
        self.change(SCHEMA, "draft", change.clone())
            .unwrap_or_else(|problem| panic!("{change}: {problem}"))
    }

    /// Returns what the properties pane says of a thing, in common or in a variant.
    fn thing(&self, target: &str, variant: &str, id: &str) -> Result<Value, Error> {
        let arguments = json!({ "target": target, "variant": variant, "id": id });
        self.call(Command::Thing, arguments)
    }

    /// Returns the values a thing in `draft` has for a property.
    fn values(&self, target: &str, id: &str, property: &str) -> Vec<String> {
        let thing = self.thing(target, "draft", id).unwrap();
        let properties = thing["properties"].as_array().unwrap().iter();
        properties
            .filter(|held| held["name"] == property)
            .map(|held| held["value"].as_str().unwrap().to_string())
            .collect()
    }

    /// Returns the ids, in short, of the things a thing in `draft` is linked to or from by a
    /// link of one name.
    fn linked(&self, id: &str, direction: &str, name: &str) -> Vec<String> {
        let thing = self.thing(MODEL, "draft", id).unwrap();
        let links = thing[direction].as_array().unwrap().iter();
        let short = |link: &Value| {
            let id = link["id"].as_str().unwrap();
            id.rsplit('#').next().unwrap().to_string()
        };
        links
            .filter(|link| link["name"] == name)
            .map(short)
            .collect()
    }

    /// Returns the change files of the tester's `draft`, by name, without their first comment:
    /// that says when, and no two runs are made at the same minute for certain.
    fn written(&self) -> Vec<(String, String)> {
        let all = files(&self.folder);
        let mine = format!("changes/{PERSON}/draft/");
        let body = |content: &[u8]| {
            let text = String::from_utf8_lossy(content);
            text.split_once('\n').unwrap().1.to_string()
        };
        all.iter()
            .filter(|(path, _)| path.starts_with(&mine) && !path.ends_with("variant.yaml"))
            .map(|(path, content)| (path.clone(), body(content)))
            .collect()
    }
}

/// Every operation on a model, once, as a person might make them one after another.
fn model_changes() -> Vec<Value> {
    vec![
        json!({ "do": "add-element", "id": "svc-evening", "class": "Service",
                "properties": { "name": ["Evening clinic"] } }),
        json!({ "do": "set-property", "id": "svc-day-surgery", "property": "description",
                "values": ["Weekdays, eight to six."] }),
        json!({ "do": "set-property", "id": "svc-evening", "property": "description",
                "values": ["Two evenings a week."] }),
        json!({ "do": "link", "source": "svc-evening", "property": "serves",
                "target": "pop-working-adults" }),
        json!({ "do": "unlink", "source": "svc-day-surgery", "property": "serves",
                "target": "pop-carers" }),
        json!({ "do": "take-value", "id": "staff-gps", "property": "description" }),
        json!({ "do": "remove-element", "id": "staff-nurses" }),
        json!({ "do": "put-back", "id": "staff-nurses" }),
    ]
}

/// Every operation on a schema, once.
fn schema_changes() -> Vec<Value> {
    vec![
        json!({ "do": "add-class", "name": "Clinic", "package": "Operations",
                "extends": ["Service"], "description": "A place people are seen." }),
        json!({ "do": "add-property", "class": "Service", "name": "opens", "range": "string",
                "description": "When it is open." }),
        json!({ "do": "allow", "class": "Service", "property": "opens", "range": "string",
                "multivalued": true }),
        json!({ "do": "add-link-type", "name": "refersTo", "source": ["Service"],
                "target": ["Service"], "description": "One service sends people to another." }),
        json!({ "do": "describe", "name": "Service", "description": "Something done for people." }),
    ]
}

#[test]
fn a_change_made_looking_at_common_goes_into_draft_and_common_is_untouched() {
    let clinic = Clinic::open("to-draft");
    let before = files(&clinic.folder);
    let add = json!({ "do": "add-element", "id": "svc-evening", "class": "Service",
                      "properties": { "name": ["Evening clinic"] } });
    let changed = clinic.change(MODEL, "common", add).unwrap();
    assert_eq!(changed["variant"], "draft");
    assert_eq!(changed["moved"], true);
    let file = format!("changes/{PERSON}/draft/0001-add-element-svc-evening.model.yaml");
    assert_eq!(changed["file"], file);
    let added = changed["added"].as_str().unwrap();
    assert!(
        added.ends_with("/corner-clinic#svc-evening"),
        "it says what there now is to select, by its id in full: {added}"
    );
    assert_eq!(changed["broke"], json!([]));

    // The variant has it, common has not, and not one of common's files has changed.
    let there = clinic.thing(MODEL, "draft", "svc-evening").unwrap();
    assert_eq!(there["name"], "Evening clinic");
    assert_eq!(there["properties"][0]["where"], "mine");
    assert_eq!(there["properties"][0]["file"], file);
    let in_common = clinic.thing(MODEL, "common", "svc-evening");
    assert!(
        matches!(in_common, Err(Error::NotFound(_))),
        "{in_common:?}"
    );
    let after = files(&clinic.folder);
    for (path, content) in &before {
        assert_eq!(after.get(path), Some(content), "{path} was changed");
    }
    let written: Vec<&String> = after
        .keys()
        .filter(|path| !before.contains_key(*path))
        .collect();
    assert_eq!(
        written,
        [&file, &format!("changes/{PERSON}/draft/variant.yaml")]
    );

    // The file is Gulliver's own YAML, with who and when and what in its first comment.
    let text = String::from_utf8_lossy(&after[&file]).to_string();
    let (comment, part) = text.split_once('\n').unwrap();
    assert!(comment.starts_with(&format!("# {PERSON}, 20")), "{comment}");
    assert!(
        comment.ends_with(": adds the Service `svc-evening`"),
        "{comment}"
    );
    assert!(
        part.starts_with("id: corner-clinic\nschemas:\n- default:@phase\nelements:\n"),
        "{part}"
    );

    // The variant is now listed, as the person's own.
    let variants = clinic.call(Command::Variants, Value::Null).unwrap();
    let draft = &variants["variants"][1];
    assert_eq!(
        (&draft["name"], &draft["mine"], &draft["shared"]),
        (&json!("draft"), &json!(true), &json!(false))
    );
    assert_eq!(draft["changes"], 1);
    // Each says whether it has changes to list, and what it can be compared with: common has
    // none, and any version can be set beside any other.
    let common = &variants["variants"][0];
    assert_eq!(
        (&common["lists_changes"], &common["compare_with"]),
        (&json!(false), &json!(["draft"]))
    );
    assert_eq!(
        (&draft["lists_changes"], &draft["compare_with"]),
        (&json!(true), &json!(["common"]))
    );
}

#[test]
fn each_operation_gives_the_same_file_every_time() {
    let run = |name: &str| {
        let clinic = Clinic::open(name);
        for change in model_changes() {
            clinic
                .change(MODEL, "common", change.clone())
                .unwrap_or_else(|e| panic!("{change}: {e}"));
        }
        for change in schema_changes() {
            clinic.schema(change);
        }
        clinic.written()
    };
    let (first, second) = (run("same-file-1"), run("same-file-2"));
    assert_eq!(first.len(), model_changes().len() + schema_changes().len());
    assert_eq!(first, second);
    let names: Vec<&str> = first
        .iter()
        .map(|(path, _)| path.rsplit('/').next().unwrap())
        .collect();
    assert_eq!(names[0], "0001-add-element-svc-evening.model.yaml");
    assert_eq!(names[7], "0008-put-back-staff-nurses.model.yaml");
    assert_eq!(names[12], "0013-describe-Service.schema.yaml");
}

#[test]
fn each_operation_on_a_model_does_what_it_says() {
    let clinic = Clinic::open("model-operations");
    let changes = model_changes();
    let checked = |answer: Value| assert_eq!(answer["broke"], json!([]), "{answer}");

    checked(clinic.change(MODEL, "common", changes[0].clone()).unwrap());
    assert_eq!(
        clinic.values(MODEL, "svc-evening", "name"),
        ["Evening clinic"]
    );

    // Setting replaces what was there, and gives a value where there was none.
    checked(clinic.model(changes[1].clone()));
    assert_eq!(
        clinic.values(MODEL, "svc-day-surgery", "description"),
        ["Weekdays, eight to six."]
    );
    checked(clinic.model(changes[2].clone()));
    assert_eq!(
        clinic.values(MODEL, "svc-evening", "description"),
        ["Two evenings a week."]
    );

    checked(clinic.model(changes[3].clone()));
    assert_eq!(
        clinic.linked("svc-evening", "out", "serves"),
        ["pop-working-adults"]
    );
    assert!(
        clinic
            .linked("svc-day-surgery", "out", "serves")
            .contains(&"pop-carers".to_string())
    );
    checked(clinic.model(changes[4].clone()));
    assert_eq!(
        clinic.linked("svc-day-surgery", "out", "serves"),
        ["pop-working-adults"]
    );

    assert_eq!(clinic.values(MODEL, "staff-gps", "description").len(), 1);
    checked(clinic.model(changes[5].clone()));
    assert!(clinic.values(MODEL, "staff-gps", "description").is_empty());

    // Removing takes the links to it too, so nothing is left pointing at nothing; putting back
    // brings it and them.
    let to_nurses = clinic.linked("staff-nurses", "in", "performedBy");
    assert_eq!(to_nurses, ["proc-consult"]);
    checked(clinic.model(changes[6].clone()));
    let gone = clinic.thing(MODEL, "draft", "staff-nurses");
    assert!(matches!(gone, Err(Error::NotFound(_))), "{gone:?}");
    assert!(clinic.linked("proc-consult", "out", "performedBy") == ["staff-gps"]);
    checked(clinic.model(changes[7].clone()));
    assert_eq!(
        clinic.values(MODEL, "staff-nurses", "name"),
        ["Practice nurses"]
    );
    assert_eq!(
        clinic.linked("staff-nurses", "in", "performedBy"),
        to_nurses
    );
    assert_eq!(
        clinic.linked("staff-nurses", "in", "operatedBy"),
        ["sys-patient-record"]
    );
}

#[test]
fn each_operation_on_a_schema_does_what_it_says() {
    let clinic = Clinic::open("schema-operations");
    let changes = schema_changes();
    let first = clinic.change(SCHEMA, "common", changes[0].clone()).unwrap();
    assert_eq!(
        (&first["variant"], &first["moved"]),
        (&json!("draft"), &json!(true))
    );
    let class = clinic.thing(SCHEMA, "draft", "Clinic").unwrap();
    assert_eq!(class["package"], "Operations");
    assert_eq!(class["about"], "A place people are seen.");
    assert!(
        class["out"]
            .as_array()
            .unwrap()
            .iter()
            .any(|link| link["label"] == "Service")
    );

    let property = |name: &str| {
        let service = clinic.thing(SCHEMA, "draft", "Service").unwrap();
        let properties = service["properties"].as_array().unwrap().clone();
        properties.into_iter().find(|held| held["name"] == name)
    };
    clinic.schema(changes[1].clone());
    let opens = property("opens").unwrap();
    assert_eq!(
        (&opens["value"], &opens["note"], &opens["where"]),
        (&json!("string"), &Value::Null, &json!("mine"))
    );
    assert_eq!(opens["about"], "When it is open.");
    clinic.schema(changes[2].clone());
    let opens = property("opens").unwrap();
    assert_eq!(opens["note"], "any number");
    assert_eq!(opens["about"], "When it is open.", "what it is for is kept");

    clinic.schema(changes[3].clone());
    clinic.schema(changes[4].clone());
    let service = clinic.thing(SCHEMA, "draft", "Service").unwrap();
    assert_eq!(service["about"], "Something done for people.");
    let common = clinic.thing(SCHEMA, "common", "Service").unwrap();
    assert_eq!(
        common["about"],
        "Something provided to a population on agreed terms."
    );

    // A model in the variant can use what the schema was given.
    let uses = json!({ "do": "add-element", "id": "clinic-1", "class": "Clinic",
                       "properties": { "name": ["Evening clinic"], "opens": ["Tuesday", "Thursday"] } });
    let used = clinic.model(uses);
    assert_eq!(used["broke"], json!([]), "{used}");

    // A list of allowed values is added to where the schema has one. Corner Clinic's schema has
    // none, so one is written by hand, as any change may be.
    let by_hand = clinic
        .folder
        .join(format!("changes/{PERSON}/draft/0090-days.schema.yaml"));
    std::fs::write(
        &by_hand,
        "id: phase\nenums:\n  - {name: Day, values: [Monday]}\n",
    )
    .unwrap();
    let added =
        clinic.schema(json!({ "do": "add-allowed-value", "list": "Day", "value": "Tuesday" }));
    assert_eq!(
        added["file"],
        format!("changes/{PERSON}/draft/0091-add-allowed-value-Day.schema.yaml")
    );
    assert_eq!(added["broke"], json!([]));
}

#[test]
fn undo_removes_the_last_change_and_only_that() {
    let clinic = Clinic::open("undo");
    let changes = model_changes();
    clinic.change(MODEL, "common", changes[0].clone()).unwrap();
    clinic.model(changes[1].clone());
    let listed = clinic
        .call(Command::Changes, json!({ "variant": "draft" }))
        .unwrap();
    let whats: Vec<&str> = listed["changes"]
        .as_array()
        .unwrap()
        .iter()
        .map(|c| c["what"].as_str().unwrap())
        .collect();
    assert_eq!(
        whats,
        [
            "sets `description` of `svc-day-surgery` to \"Weekdays, eight to six.\"",
            "adds the Service `svc-evening`",
        ]
    );
    assert_eq!(listed["changes"][0]["who"], PERSON);
    assert_eq!(listed["changes"][0]["mine"], true);

    let undone = clinic
        .call(Command::Undo, json!({ "variant": "draft" }))
        .unwrap();
    assert_eq!(undone["what"], whats[0]);
    assert_eq!(
        clinic.values(MODEL, "svc-day-surgery", "description"),
        ["Weekdays, half past eight to six."]
    );
    assert_eq!(
        clinic.values(MODEL, "svc-evening", "name"),
        ["Evening clinic"]
    );
    clinic
        .call(Command::Undo, json!({ "variant": "draft" }))
        .unwrap();
    let nothing = clinic.call(Command::Undo, json!({ "variant": "draft" }));
    assert!(
        matches!(&nothing, Err(Error::Invalid(why)) if why.contains("no change of your own")),
        "{nothing:?}"
    );
    let common = clinic.call(Command::Undo, json!({ "variant": "common" }));
    assert!(matches!(common, Err(Error::Invalid(_))));
}

#[test]
fn a_change_that_fails_the_check_is_kept_and_the_failure_is_shown_beside_it() {
    let clinic = Clinic::open("check");
    let good = clinic
        .change(MODEL, "common", model_changes()[0].clone())
        .unwrap();
    assert_eq!(
        good["failures"],
        json!([]),
        "Corner Clinic passes Gulliver's check as it stands"
    );
    let wrong = clinic.model(json!({ "do": "add-element", "id": "x1", "class": "Nonsense" }));
    let broke = wrong["broke"].as_array().unwrap();
    assert_eq!(broke.len(), 1, "{wrong}");
    assert_eq!(broke[0]["target"], MODEL);
    assert!(
        broke[0]["message"]
            .as_str()
            .unwrap()
            .contains("undeclared type"),
        "{wrong}"
    );

    // It does not stop the work, and the list says which change it came with.
    clinic.model(model_changes()[1].clone());
    let listed = clinic
        .call(Command::Changes, json!({ "variant": "draft" }))
        .unwrap();
    let broken: Vec<usize> = listed["changes"]
        .as_array()
        .unwrap()
        .iter()
        .map(|c| c["broke"].as_array().unwrap().len())
        .collect();
    assert_eq!(broken, [0, 1, 0]);
    assert_eq!(listed["failures"].as_array().unwrap().len(), 1);

    // A schema's change is checked against the models written with it.
    let needs = json!({ "do": "add-property", "class": "Staff", "name": "grade", "range": "string", "required": true });
    let needed = clinic.schema(needs);
    assert!(
        needed["broke"]
            .as_array()
            .unwrap()
            .iter()
            .any(|failure| failure["target"] == MODEL),
        "{needed}"
    );
}

#[test]
fn a_change_gulliver_cannot_read_is_not_kept() {
    let clinic = Clinic::open("unreadable");
    let before = files(&clinic.folder);
    // The bench sees that the element has a description; only Gulliver sees that it is not this.
    let no_such_value = json!({ "do": "take-value", "id": "staff-gps", "property": "description",
                                "value": "Not what it says." });
    let refused = clinic.change(MODEL, "common", no_such_value);
    assert!(
        matches!(&refused, Err(Error::Invalid(why)) if why.contains("the change was not made") && why.contains("matches nothing")),
        "{refused:?}"
    );
    let left: Vec<String> = files(&clinic.folder)
        .into_keys()
        .filter(|path| !before.contains_key(path))
        .collect();
    assert_eq!(left, [format!("changes/{PERSON}/draft/variant.yaml")]);
    // The variant is still read, and the next change is the first.
    let next = clinic.model(model_changes()[0].clone());
    assert!(next["file"].as_str().unwrap().contains("/0001-"), "{next}");
}

#[test]
fn a_change_that_is_no_change_is_refused_and_says_why() {
    let clinic = Clinic::open("refused");
    let refused =
        |target: &str, variant: &str, change: Value| match clinic.change(target, variant, change) {
            Err(Error::Invalid(why)) | Err(Error::NotFound(why)) => why,
            other => panic!("{other:?}"),
        };
    let class = json!({ "do": "add-class", "name": "X" });
    assert!(refused(MODEL, "draft", class.clone()).contains("`add-class` changes a schema"));
    assert!(refused(SCHEMA, "nowhere", class).contains("no variant named `nowhere`"));
    let again = json!({ "do": "add-element", "id": "staff-gps", "class": "Staff" });
    assert!(
        refused(MODEL, "common", again).contains("already has an element with the id `staff-gps`")
    );
    let spaced = json!({ "do": "add-element", "id": "two words", "class": "Staff" });
    assert!(refused(MODEL, "common", spaced).contains("cannot be an element's id"));
    let nobody = json!({ "do": "remove-element", "id": "nobody" });
    assert!(refused(MODEL, "common", nobody).contains("`nobody` is not in"));
    let nothing = json!({ "do": "take-value", "id": "staff-nurses", "property": "description" });
    assert!(refused(MODEL, "common", nothing).contains("has no value for `description`"));
    let said = json!({ "do": "set-property", "id": "staff-nurses", "property": "name",
                       "values": ["Practice nurses"] });
    assert!(refused(MODEL, "common", said).contains("already says that for `name`"));
    let link = |does: &str, target: &str| json!({ "do": does, "source": "svc-day-surgery", "property": "serves", "target": target });
    assert!(refused(MODEL, "common", link("link", "pop-carers")).contains("is already linked to"));
    assert!(refused(MODEL, "common", link("unlink", "staff-gps")).contains("has no link to"));
    let not_removed = json!({ "do": "put-back", "id": "staff-gps" });
    assert!(refused(MODEL, "common", not_removed).contains("has not been removed"));
    let no_class = json!({ "do": "add-property", "class": "Nope", "name": "x", "range": "string" });
    assert!(refused(SCHEMA, "common", no_class).contains("declares no class named `Nope`"));
    let taken = json!({ "do": "add-class", "name": "Service" });
    assert!(refused(SCHEMA, "common", taken).contains("already has a class named `Service`"));
    let unknown = clinic.call(
        Command::Change,
        json!({ "target": MODEL, "change": { "do": "explode" } }),
    );
    assert!(
        matches!(&unknown, Err(Error::Invalid(why)) if why.contains("unknown variant `explode`")),
        "{unknown:?}"
    );
    // Nothing was written for any of them.
    assert!(!clinic.folder.join("changes").exists());
}

#[test]
fn a_new_variant_is_a_folder_of_the_persons_own_that_changes_go_into() {
    let clinic = Clinic::open("new-variant");
    let made = clinic
        .call(
            Command::NewVariant,
            json!({ "name": "evening", "about": "Opening in the evening." }),
        )
        .unwrap();
    assert_eq!(
        (&made["name"], &made["mine"], &made["changes"]),
        (&json!("evening"), &json!(true), &json!(0))
    );
    assert!(
        clinic
            .folder
            .join(format!("changes/{PERSON}/evening/variant.yaml"))
            .is_file()
    );

    // It reads as common does until something is changed in it.
    let contents = |variant: &str| {
        clinic
            .call(
                Command::Contents,
                json!({ "target": MODEL, "variant": variant }),
            )
            .unwrap()
    };
    assert_eq!(contents("evening"), contents("common"));
    let changed = clinic
        .change(MODEL, "evening", model_changes()[0].clone())
        .unwrap();
    assert_eq!(
        (&changed["variant"], &changed["moved"]),
        (&json!("evening"), &json!(false))
    );
    assert_eq!(contents("evening")["count"], 26);
    assert_eq!(contents("common")["count"], 25);

    let variants = clinic.call(Command::Variants, Value::Null).unwrap();
    let listed: Vec<(&str, &str)> = variants["variants"]
        .as_array()
        .unwrap()
        .iter()
        .map(|v| (v["name"].as_str().unwrap(), v["about"].as_str().unwrap()))
        .collect();
    assert_eq!(
        listed,
        [
            ("common", "What everyone on the project works from."),
            ("evening", "Opening in the evening.")
        ]
    );

    let refused = |name: &str| match clinic.call(Command::NewVariant, json!({ "name": name })) {
        Err(Error::Invalid(why)) => why,
        other => panic!("{other:?}"),
    };
    assert!(refused("evening").contains("already a variant named `evening`"));
    assert!(refused("common").contains("cannot be a variant's name"));
    assert!(refused("../elsewhere").contains("cannot be a variant's name"));
    // Another person does not see it.
    let theirs = clinic
        .bench
        .call("someone-else", Command::Variants, &Value::Null)
        .unwrap();
    assert_eq!(theirs["variants"].as_array().unwrap().len(), 1);
}

#[test]
fn a_change_file_written_by_hand_is_followed() {
    let clinic = Clinic::open("by-hand");
    clinic
        .change(MODEL, "common", model_changes()[0].clone())
        .unwrap();
    let stamp = |variant: &str| {
        clinic
            .call(Command::Stamp, json!({ "variant": variant }))
            .unwrap()["stamp"]
            .clone()
    };
    let (before, common_before) = (stamp("draft"), stamp("common"));
    let by_hand = clinic
        .folder
        .join(format!("changes/{PERSON}/draft/0002-by-hand.model.yaml"));
    let text = "id: corner-clinic\nschemas: [\"default:@phase\"]\nelements:\n  - {id: staff-pharmacist, type: Staff, properties: {name: [\"Pharmacist\"]}}\n";
    std::fs::write(&by_hand, text).unwrap();
    assert_ne!(
        stamp("draft"),
        before,
        "the variant's stamp changes when a file of it does"
    );
    assert_eq!(stamp("common"), common_before, "and common's does not");
    assert_eq!(
        clinic.values(MODEL, "staff-pharmacist", "name"),
        ["Pharmacist"]
    );
    let listed = clinic
        .call(Command::Changes, json!({ "variant": "draft" }))
        .unwrap();
    assert_eq!(listed["changes"][0]["what"], "0002-by-hand.model.yaml");
    assert_eq!(listed["changes"][0]["who"], Value::Null);
    // The next change is numbered after it.
    let next = clinic.model(model_changes()[1].clone());
    assert!(
        next["file"]
            .as_str()
            .unwrap()
            .contains("/0003-set-property-"),
        "{next}"
    );
}

#[test]
fn corner_clinic_itself_is_never_changed_by_these_tests() {
    // A person may have tried the bench on the example, and what they changed there is theirs.
    // The tests work on copies, as their own person, and leave nothing of that person's here.
    assert!(!Path::new(&demo()).join("changes").join(PERSON).exists());
}

#[test]
fn offers_says_what_can_be_added_and_what_a_thing_may_be_given() {
    let clinic = Clinic::open("offers");
    let offers = |target: &str, variant: &str, id: Option<&str>| {
        let arguments = json!({ "target": target, "variant": variant, "id": id });
        clinic.call(Command::Offers, arguments).unwrap()
    };
    let names = |list: &Value| -> Vec<String> {
        let name = |item: &Value| item["name"].as_str().unwrap().to_string();
        list.as_array().unwrap().iter().map(name).collect()
    };
    // A model is offered its schemas' classes, and an element the properties of its class.
    let of_model = offers(MODEL, "common", Some("svc-day-surgery"));
    assert!(names(&of_model["classes"]).contains(&"Service".to_string()));
    let serves = of_model["properties"]
        .as_array()
        .unwrap()
        .iter()
        .find(|p| p["name"] == "serves");
    let serves = serves.expect("a service may serve a population");
    assert_eq!(
        (&serves["holds"], &serves["link"], &serves["many"]),
        (&json!("Population"), &json!(true), &json!(true))
    );
    assert!(names(&of_model["properties"]).contains(&"name".to_string()));
    // A link is offered only the elements it can hold, less those it holds already.
    let offered = |name: &str| -> Vec<Value> {
        let properties = of_model["properties"].as_array().unwrap();
        let property = properties.iter().find(|p| p["name"] == name).unwrap();
        property["to"].as_array().unwrap().clone()
    };
    let needs = offered("addresses");
    assert!(needs.contains(&json!(
        { "id": "need-out-of-hours", "name": "An appointment outside working hours", "class": "Need" }
    )));
    assert!(needs.iter().all(|element| element["class"] == "Need"));
    assert_eq!(offered("serves"), Vec::<Value>::new(), "it serves them all");
    assert_eq!(offered("name"), Vec::<Value>::new(), "a value is no link");
    assert_eq!(of_model["removed"], json!([]));
    assert_eq!(of_model["values"], json!([]));

    // What was removed is offered back until it is put back.
    let removal = json!({ "do": "remove-element", "id": "staff-nurses" });
    let removed = clinic.change(MODEL, "common", removal).unwrap();
    // The change says what it removed, so whoever had it selected knows it is gone.
    assert_eq!(removed["removed"], "staff-nurses");
    assert!(removed["added"].is_null(), "and it added nothing");
    assert_eq!(
        offers(MODEL, "draft", None)["removed"],
        json!(["staff-nurses"])
    );
    assert_eq!(offers(MODEL, "common", None)["removed"], json!([]));
    let back = clinic.model(json!({ "do": "put-back", "id": "staff-nurses" }));
    assert!(back["removed"].is_null(), "putting back removes nothing");
    // And it says what is there again, so whoever put it back can go on with it.
    assert!(back["added"].as_str().unwrap().ends_with("#staff-nurses"));
    assert_eq!(offers(MODEL, "draft", None)["removed"], json!([]));

    // A schema is offered its packages, what a property can hold, and a class's own properties.
    let of_schema = offers(SCHEMA, "common", Some("Service"));
    assert!(
        of_schema["packages"]
            .as_array()
            .unwrap()
            .contains(&json!("Operations"))
    );
    assert_eq!(of_schema["values"][0], "string");
    assert!(names(&of_schema["properties"]).contains(&"serves".to_string()));

    // An element of a kind of the class a link holds is offered too.
    clinic.schema(json!({ "do": "add-class", "name": "UrgentNeed", "extends": ["Need"] }));
    clinic.model(json!({ "do": "add-element", "id": "need-today", "class": "UrgentNeed" }));
    let in_draft = offers(MODEL, "draft", Some("svc-day-surgery"));
    let properties = in_draft["properties"].as_array().unwrap();
    let addresses = properties
        .iter()
        .find(|p| p["name"] == "addresses")
        .unwrap();
    let offered = names(&addresses["to"]);
    assert!(offered.contains(&"need-today".to_string()), "{offered:?}");
}
