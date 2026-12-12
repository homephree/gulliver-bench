//! B5, adopt (DESIGN.md §4.8, §12): common moved on by a variant. Common's tests decide, a test
//! the variant changed is shown, and common afterwards says exactly what the variant said.

mod common;

use bench_core::{Bench, Command, Error};
use common::{PERSON, copy, files};
use serde_json::{Value, json};
use std::path::{Path, PathBuf};

const MODEL: &str = "model:@corner-clinic";
const SCHEMA: &str = "schema:@phase";
/// The variant the tests work in.
const EVENING: &str = "evening";
/// A second person, with changes of their own to the variant.
const BEN: &str = "ben";
/// Common's test file, as the project shows it.
const TESTS: &str = "tests/corner-clinic.test.yaml";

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

fn describe(id: &str, words: &str) -> Value {
    json!({ "do": "set-property", "id": id, "property": "description", "values": [words] })
}

/// A copy of Corner Clinic with a variant that changes the schema and three packages of the
/// model, not yet shared.
fn worked_on(name: &str) -> (Bench, PathBuf) {
    let project = copy(name);
    let bench = Bench::open(&project).unwrap();
    let about = json!({ "name": EVENING, "about": "Opening in the evening." });
    call(&bench, PERSON, Command::NewVariant, about);
    let class = json!({ "do": "add-class", "name": "Clinic", "package": "Operations",
                        "extends": ["Service"], "description": "A place people are seen." });
    change(&bench, PERSON, SCHEMA, class);
    let opens =
        json!({ "do": "add-property", "class": "Clinic", "name": "opens", "range": "string" });
    change(&bench, PERSON, SCHEMA, opens);
    let evening = json!({ "do": "add-element", "id": "svc-evening", "class": "Service",
                          "properties": { "name": ["Evening clinic"] } });
    change(&bench, PERSON, MODEL, evening);
    change(
        &bench,
        PERSON,
        MODEL,
        describe("svc-evening", "Two evenings a week."),
    );
    let serves = json!({ "do": "link", "source": "svc-evening", "property": "serves",
                         "target": "pop-working-adults" });
    change(&bench, PERSON, MODEL, serves);
    change(
        &bench,
        PERSON,
        MODEL,
        json!({ "do": "remove-element", "id": "staff-reception" }),
    );
    change(
        &bench,
        PERSON,
        MODEL,
        json!({ "do": "take-value", "id": "staff-gps", "property": "description" }),
    );
    change(
        &bench,
        PERSON,
        MODEL,
        describe("pop-carers", "People who look after someone at home."),
    );
    change(
        &bench,
        PERSON,
        MODEL,
        describe("int-evening-opening", "Open two evenings a week."),
    );
    (bench, project)
}

/// The evening clinic made to meet the need the project is about: what one of common's tests
/// says nothing does.
fn meet_the_need(bench: &Bench) {
    let addresses = json!({ "do": "link", "source": "svc-evening", "property": "addresses",
                            "target": "need-out-of-hours" });
    change(bench, PERSON, MODEL, addresses);
}

fn share(bench: &Bench, person: &str) {
    call(
        bench,
        person,
        Command::Share,
        json!({ "variant": EVENING, "overrule": "write" }),
    );
}

/// Takes out of an answer what says how a version differs from common: a variant marks what it
/// changed, and common marks nothing.
fn unmarked(value: Value) -> Value {
    match value {
        Value::Object(fields) => {
            let marks = ["change", "was", "was_name"];
            let kept = fields
                .into_iter()
                .filter(|(name, _)| !marks.contains(&name.as_str()));
            Value::Object(kept.map(|(name, value)| (name, unmarked(value))).collect())
        }
        Value::Array(items) => Value::Array(items.into_iter().map(unmarked).collect()),
        other => other,
    }
}

/// What a version says of the schema and the model, with nothing of which version it is: the
/// words and the tables.
fn said(bench: &Bench, person: &str, variant: &str) -> Vec<Value> {
    let view = |target: &str, view: &str, part: &str| {
        let ask = json!({ "target": target, "variant": variant, "view": view });
        unmarked(call(bench, person, Command::View, ask)[part].clone())
    };
    vec![
        view(MODEL, "text", "sections"),
        view(MODEL, "table", "tables"),
        view(SCHEMA, "text", "sections"),
        view(SCHEMA, "table", "tables"),
    ]
}

/// Returns the tests of an answer of `adopt`, each as its id, what became of it, and what the
/// variant did to it.
fn tests(adopted: &Value) -> Vec<(String, String, String)> {
    let word = |value: &Value| value.as_str().unwrap_or("-").to_string();
    let tests = adopted["tests"].as_array().unwrap().iter();
    tests
        .map(|test| {
            (
                word(&test["id"]),
                word(&test["outcome"]),
                word(&test["change"]),
            )
        })
        .collect()
}

/// Returns the files an answer of `adopt` lists, each with what is done to it.
fn written(adopted: &Value) -> Vec<(String, String)> {
    let files = adopted["files"].as_array().unwrap().iter();
    let pair = |file: &Value| {
        let word = |name: &str| file[name].as_str().unwrap().to_string();
        (word("file"), word("how"))
    };
    files.map(pair).collect()
}

fn text(project: &Path, file: &str) -> String {
    String::from_utf8(files(project)[file].clone()).unwrap()
}

#[test]
fn a_variant_is_adopted_and_common_says_what_it_said() {
    let (bench, project) = worked_on("adopt-whole");
    share(&bench, PERSON);
    let before = files(&project);
    let as_variant = said(&bench, PERSON, EVENING);
    let of_variant = json!({ "variant": EVENING });

    // Asked only to look, it says what adopting would do, and writes nothing.
    let ready = call(&bench, PERSON, Command::Adopt, of_variant.clone());
    assert_eq!(
        (&ready["outcome"], &ready["differs"]),
        (&json!("ready"), &json!([]))
    );
    let passing = |id: &str| (id.to_string(), "pass".to_string(), "-".to_string());
    assert_eq!(
        tests(&ready),
        [
            "model-is-sound",
            "needs-no-service-meets",
            "every-option-has-a-cost"
        ]
        .map(passing)
    );
    let pair = |file: &str, how: &str| (file.to_string(), how.to_string());
    let expected = [
        pair("schemas/phase-operations.schema.yaml", "new"),
        pair("models/interest.model.yaml", "merged"),
        pair("models/operations.model.yaml", "merged"),
        pair("models/policy.model.yaml", "merged"),
    ];
    assert_eq!(written(&ready), expected);
    assert_eq!(files(&project), before);

    // Told to write, it adopts: the same files, and the proof made.
    let adopted = call(
        &bench,
        PERSON,
        Command::Adopt,
        json!({ "variant": EVENING, "write": "yes" }),
    );
    assert_eq!(
        (&adopted["outcome"], &adopted["differs"]),
        (&json!("adopted"), &json!([]))
    );
    assert_eq!(written(&adopted), expected);

    // Common says what the variant said, and the variant is gone.
    assert_eq!(said(&bench, PERSON, "common"), as_variant);
    let after = files(&project);
    assert!(
        !after.keys().any(|path| path.starts_with("variants/")),
        "{:?}",
        after.keys()
    );
    let variants = call(&bench, PERSON, Command::Variants, Value::Null);
    let names: Vec<&str> = variants["variants"]
        .as_array()
        .unwrap()
        .iter()
        .map(|v| v["name"].as_str().unwrap())
        .collect();
    assert_eq!(names, ["common"]);

    // Only the files it named were written, and they take nothing away from themselves.
    let touched: Vec<&String> = after
        .keys()
        .filter(|path| before.get(*path) != after.get(*path))
        .collect();
    let named: Vec<String> = expected.iter().map(|(file, _)| file.clone()).collect();
    assert!(
        touched.iter().all(|path| named.contains(path)),
        "{touched:?}"
    );
    let operations = text(&project, "models/operations.model.yaml");
    assert!(
        operations.starts_with("# Corner Clinic, package Operations"),
        "{operations}"
    );
    assert!(operations.contains("svc-evening") && !operations.contains("staff-reception"));
    for word in ["retract:", "unset:", "unlink:"] {
        assert!(!operations.contains(word), "{word} in common's own file");
    }
    assert!(text(&project, "schemas/phase-operations.schema.yaml").contains("name: Clinic"));
}

#[test]
fn an_unmet_test_stops_it() {
    let (bench, project) = worked_on("adopt-unmet");
    meet_the_need(&bench);
    share(&bench, PERSON);
    let before = files(&project);

    let stopped = call(
        &bench,
        PERSON,
        Command::Adopt,
        json!({ "variant": EVENING, "write": "yes" }),
    );

    assert_eq!(stopped["outcome"], "tests-unmet");
    let unmet: Vec<&Value> = stopped["tests"]
        .as_array()
        .unwrap()
        .iter()
        .filter(|test| test["outcome"] != "pass")
        .collect();
    assert_eq!(unmet.len(), 1, "{unmet:?}");
    assert_eq!(
        (
            &unmet[0]["id"],
            &unmet[0]["outcome"],
            &unmet[0]["change"],
            &unmet[0]["file"],
            &unmet[0]["target"]
        ),
        (
            &json!("needs-no-service-meets"),
            &json!("fail"),
            &Value::Null,
            &json!(TESTS),
            &json!(MODEL)
        )
    );
    assert!(
        unmet[0]["detail"]
            .as_str()
            .is_some_and(|detail| !detail.is_empty())
    );
    assert_eq!(stopped["files"], json!([]));
    assert_eq!(files(&project), before);
}

/// Common's test file with the one answer the variant means to change: the need is met now.
fn changed_tests(project: &Path) -> String {
    let common = text(project, TESTS);
    let old = "      rows:\n        - [\"An appointment outside working hours\"]\n";
    assert!(common.contains(old), "{common}");
    let changed = common.replace(old, "      rows: []\n");
    format!(
        "{changed}\n  - id: evening-clinic-is-there\n    query: |\n      ASK {{ ?service default:name \"Evening clinic\" }}\n    expect: {{ask: true}}\n"
    )
}

#[test]
fn a_changed_test_is_shown_and_adopted_with_the_variant() {
    let (bench, project) = worked_on("adopt-changed-test");
    meet_the_need(&bench);
    // A test is a file: the variant carries its own of the same name.
    let mine = project.join(format!("changes/{PERSON}/{EVENING}/tests"));
    std::fs::create_dir_all(&mine).unwrap();
    std::fs::write(
        mine.join("corner-clinic.test.yaml"),
        changed_tests(&project),
    )
    .unwrap();
    share(&bench, PERSON);
    assert!(
        project
            .join(format!("variants/{EVENING}/{TESTS}"))
            .is_file()
    );
    assert!(!mine.exists());

    let adopted = call(
        &bench,
        PERSON,
        Command::Adopt,
        json!({ "variant": EVENING, "write": "yes" }),
    );

    assert_eq!(adopted["outcome"], "adopted");
    let row = |id: &str, change: &str| (id.to_string(), "pass".to_string(), change.to_string());
    assert_eq!(
        tests(&adopted),
        [
            row("model-is-sound", "-"),
            row("needs-no-service-meets", "changed"),
            row("every-option-has-a-cost", "-"),
            row("evening-clinic-is-there", "added"),
        ]
    );
    assert!(written(&adopted).contains(&(TESTS.to_string(), "replaced".to_string())));
    // The variant's test file is common's now.
    assert!(text(&project, TESTS).contains("evening-clinic-is-there"));
}

#[test]
fn what_cannot_be_proved_is_not_adopted() {
    let (bench, project) = worked_on("adopt-unproved");
    let refers = json!({ "do": "add-link-type", "name": "refersTo", "source": ["Service"],
                         "target": ["Service"] });
    change(&bench, PERSON, SCHEMA, refers);
    // A file written by hand that says what the bench does not write: a link with an id of its
    // own. The model is sound with it, so common's tests have nothing against it.
    let by_hand = "# tester, 2026-12-11 10:00: a link with a name of its own\n\
        id: corner-clinic\n\
        schemas: [default:@phase]\n\
        relationships:\n\
        \x20 - {id: link-surgery-refers, type: refersTo, source: svc-day-surgery, target: svc-prescriptions}\n";
    let mine = project.join(format!("changes/{PERSON}/{EVENING}"));
    std::fs::write(mine.join("0099-link-svc-day-surgery.model.yaml"), by_hand).unwrap();
    share(&bench, PERSON);
    let before = files(&project);

    let stopped = call(
        &bench,
        PERSON,
        Command::Adopt,
        json!({ "variant": EVENING, "write": "yes" }),
    );

    assert_eq!(stopped["outcome"], "not-the-same");
    let differs = stopped["differs"].as_array().unwrap();
    assert!(!differs.is_empty());
    let subject = |differs: &Value| differs["subject"].as_str().unwrap().to_string();
    assert!(
        differs
            .iter()
            .all(|differs| subject(differs).ends_with("#link-surgery-refers"))
    );
    assert_eq!(files(&project), before);
}

#[test]
fn a_new_file_the_library_does_not_read_is_not_kept() {
    let (bench, project) = worked_on("adopt-unread");
    // A library that reads no schema file of the project's own.
    let library = text(&project, "gulliver.yaml").replace("  - \"schemas/*.schema.yaml\"\n", "");
    std::fs::write(project.join("gulliver.yaml"), library).unwrap();
    share(&bench, PERSON);
    let before = files(&project);

    let stopped = call(
        &bench,
        PERSON,
        Command::Adopt,
        json!({ "variant": EVENING, "write": "yes" }),
    );

    assert_eq!(stopped["outcome"], "not-read");
    assert_eq!(
        stopped["unread"],
        json!(["schemas/phase-operations.schema.yaml"])
    );
    assert_eq!(files(&project), before);
    // The folder made for the new file is taken away with it.
    assert!(!project.join("schemas").exists());
}

#[test]
fn unshared_changes_stay_as_a_variant_of_their_own() {
    let (bench, project) = worked_on("adopt-unshared");
    share(&bench, PERSON);
    change(
        &bench,
        BEN,
        MODEL,
        describe("svc-evening", "Every weekday evening."),
    );
    let as_ben = said(&bench, BEN, EVENING);
    let bens = format!("changes/{BEN}/{EVENING}/0001-set-property-svc-evening.model.yaml");
    let his = text(&project, &bens);

    let adopted = call(
        &bench,
        PERSON,
        Command::Adopt,
        json!({ "variant": EVENING, "write": "yes" }),
    );

    assert_eq!(adopted["outcome"], "adopted");
    // His change is as he left it, and reads as it did: on the new common.
    assert_eq!(text(&project, &bens), his);
    assert_eq!(said(&bench, BEN, EVENING), as_ben);
    let variants = call(&bench, BEN, Command::Variants, Value::Null);
    let evening = variants["variants"]
        .as_array()
        .unwrap()
        .iter()
        .find(|v| v["name"] == EVENING);
    assert_eq!(evening.unwrap()["shared"], false);
    // To anyone else there is no such variant now.
    let gone = bench
        .call(PERSON, Command::Changes, &json!({ "variant": EVENING }))
        .unwrap_err();
    assert!(matches!(gone, Error::NotFound(_)), "{gone}");
}

#[test]
fn only_a_shared_variant_is_adopted() {
    let (bench, _) = worked_on("adopt-not-shared");
    let refused = |ask: Value| match bench.call(PERSON, Command::Adopt, &ask) {
        Err(Error::Invalid(why)) => why,
        other => panic!("{ask}: {other:?}"),
    };
    assert!(refused(json!({ "variant": EVENING })).contains("is not shared"));
    assert!(refused(json!({ "variant": "common" })).contains("Name a shared variant"));
}

#[test]
fn an_id_another_variant_gives_too_stops_it() {
    /// Another variant, which gives a new element the id the evening clinic has.
    const WEEKENDS: &str = "weekends";
    let (bench, project) = worked_on("adopt-clash");
    share(&bench, PERSON);
    let about = json!({ "name": WEEKENDS, "about": "Opening at the weekend." });
    call(&bench, BEN, Command::NewVariant, about);
    let saturday = json!({ "do": "add-element", "id": "svc-evening", "class": "Service",
                           "properties": { "name": ["Saturday clinic"] } });
    let ask = json!({ "target": MODEL, "variant": WEEKENDS, "change": saturday });
    call(&bench, BEN, Command::Change, ask);
    let adopt = |person: &str, ask: Value| call(&bench, person, Command::Adopt, ask);

    // It is found among the variants the person can read: Ben's is his own so far.
    let unseen = adopt(PERSON, json!({ "variant": EVENING }));
    assert_eq!(unseen["outcome"], "ready");
    assert_eq!(unseen["clashes"], json!([]));
    let seen = adopt(BEN, json!({ "variant": EVENING }));
    assert_eq!(seen["outcome"], "ids-clash");

    // Shared, anyone is told, and nothing is written.
    call(&bench, BEN, Command::Share, json!({ "variant": WEEKENDS }));
    let before = files(&project);
    let stopped = adopt(PERSON, json!({ "variant": EVENING, "write": "yes" }));
    assert_eq!(stopped["outcome"], "ids-clash");
    let clash = json!([{ "target": MODEL, "id": "svc-evening", "variants": [WEEKENDS] }]);
    assert_eq!(stopped["clashes"], clash);
    assert_eq!(
        files(&project),
        before,
        "an adoption that is stopped writes nothing"
    );

    // Told to, it is adopted all the same, and says what it clashed with.
    let ask = json!({ "variant": EVENING, "write": "yes", "clash": "adopt" });
    let adopted = adopt(PERSON, ask);
    assert_eq!(adopted["outcome"], "adopted");
    assert_eq!(adopted["clashes"], clash);
}
