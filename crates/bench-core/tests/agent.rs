//! B7, the agent (DESIGN.md §7, §12): everything in the project can be read, a file is written
//! only inside the person's own changes, and every write is answered with the variant's check.
//! The limit is the bench's, by path, whoever asks and by whatever way in.

mod common;

use bench_core::check::Checked;
use bench_core::{Bench, Command, Error, Reach};
use common::{PERSON, copy, demo, files};
use serde_json::{Value, json};
use std::path::Path;

const MODEL: &str = "model:@corner-clinic";
const SCHEMA: &str = "schema:@phase";
/// The variant the tests work in.
const EVENING: &str = "evening";
/// A second person.
const BEN: &str = "ben";

fn call(bench: &Bench, person: &str, command: Command, arguments: Value) -> Value {
    bench
        .call(person, command, &arguments)
        .unwrap_or_else(|problem| panic!("{command}: {problem}"))
}

/// A copy of Corner Clinic in which the tester has a variant with one change.
fn worked_on(name: &str) -> (Bench, std::path::PathBuf) {
    let project = copy(name);
    let bench = Bench::open(&project).unwrap();
    let about = json!({ "name": EVENING, "about": "Opening in the evening." });
    call(&bench, PERSON, Command::NewVariant, about);
    let evening = json!({ "do": "add-element", "id": "svc-evening", "class": "Service",
                          "properties": { "name": ["Evening clinic"] } });
    let ask = json!({ "target": MODEL, "variant": EVENING, "change": evening });
    call(&bench, PERSON, Command::Change, ask);
    (bench, project)
}

fn write(bench: &Bench, person: &str, file: &str, text: &str) -> Result<Value, Error> {
    bench.call(
        person,
        Command::WriteFile,
        &json!({ "file": file, "text": text }),
    )
}

fn read(bench: &Bench, person: &str, file: &str) -> Result<Value, Error> {
    bench.call(person, Command::ReadFile, &json!({ "file": file }))
}

/// A change file as a person or an agent writes one by hand: one more service.
const SATURDAY: &str = "id: corner-clinic\nschemas:\n  - default:@phase\nelements:\n  \
    - {id: svc-saturday, type: Service, properties: {name: [\"Saturday clinic\"]}}\n";

fn names(bench: &Bench, variant: &str) -> Vec<String> {
    let ask = json!({ "target": MODEL, "variant": variant });
    let contents = call(bench, PERSON, Command::Contents, ask);
    let packages = contents["packages"].as_array().unwrap().iter();
    let things = packages.flat_map(|package| package["things"].as_array().unwrap());
    things
        .map(|thing| thing["name"].as_str().unwrap().to_string())
        .collect()
}

#[test]
fn a_write_outside_my_changes_is_refused() {
    let (bench, project) = worked_on("agent-outside");
    call(
        &bench,
        PERSON,
        Command::Share,
        json!({ "variant": EVENING }),
    );
    call(
        &bench,
        BEN,
        Command::NewVariant,
        json!({ "name": "bens", "about": "Ben's own." }),
    );
    let before = files(&project);

    let mine = format!("changes/{PERSON}");
    let outside = [
        // Common's own files, the project's, and a new file beside them.
        "models/operations.model.yaml".to_string(),
        "models/new.model.yaml".to_string(),
        "bench.yaml".to_string(),
        "texts/why.md".to_string(),
        // A shared variant's folder: that is written by `share`.
        format!("variants/{EVENING}/0002-more.model.yaml"),
        // Another person's changes.
        format!("changes/{BEN}/bens/0001-more.model.yaml"),
        // The person's own folder, but in no variant.
        format!("{mine}/loose.model.yaml"),
        format!("{mine}/common/0001-more.model.yaml"),
        // Out of the folder by the way up, and from the top of the disk.
        format!("{mine}/{EVENING}/../../../models/new.model.yaml"),
        "../outside.model.yaml".to_string(),
        project.join("models/new.model.yaml").display().to_string(),
        String::new(),
    ];
    for file in &outside {
        let refused = write(&bench, PERSON, file, SATURDAY).unwrap_err();
        assert!(
            matches!(refused, Error::NotAllowed(_)),
            "{file}: {refused:?}"
        );
    }
    // A variant that is not there is not made by writing into it.
    let nowhere = write(
        &bench,
        PERSON,
        &format!("{mine}/nowhere/0001-x.model.yaml"),
        SATURDAY,
    );
    assert!(matches!(nowhere, Err(Error::NotFound(_))), "{nowhere:?}");
    assert_eq!(files(&project), before, "nothing was written");
}

#[cfg(unix)]
#[test]
fn a_link_that_leads_out_of_my_changes_gets_nothing_written_where_it_leads() {
    let (bench, project) = worked_on("agent-link");
    let mine = project.join(format!("changes/{PERSON}/{EVENING}"));
    std::os::unix::fs::symlink(project.join("models"), mine.join("out")).unwrap();
    std::os::unix::fs::symlink(project.join("bench.yaml"), mine.join("project.yaml")).unwrap();
    let before = files(&project);

    for file in [
        "out/new.model.yaml",
        "out/deeper/new.model.yaml",
        "project.yaml",
    ] {
        let file = format!("changes/{PERSON}/{EVENING}/{file}");
        let refused = write(&bench, PERSON, &file, SATURDAY).unwrap_err();
        assert!(
            matches!(refused, Error::NotAllowed(_)),
            "{file}: {refused:?}"
        );
    }
    assert_eq!(
        files(&project),
        before,
        "nothing was written, and no folder made"
    );
    assert!(!project.join("models/deeper").exists());
}

#[test]
fn a_file_written_in_my_changes_is_read_and_answered_with_the_check() {
    let (bench, project) = worked_on("agent-write");
    let before = files(&project);
    let file = format!("changes/{PERSON}/{EVENING}/0002-saturday.model.yaml");
    let written = write(&bench, PERSON, &file, SATURDAY).unwrap();
    assert_eq!(
        (&written["file"], &written["variant"]),
        (&json!(file), &json!(EVENING))
    );
    assert_eq!(
        written["check"],
        json!({ "failures": [], "texts": [], "views": [], "skipped": [], "unreadable": null })
    );

    // It is the one file written, and the variant now says what it says.
    let after = files(&project);
    let new: Vec<&String> = after
        .keys()
        .filter(|path| !before.contains_key(*path))
        .collect();
    assert_eq!(new, [&file]);
    assert!(names(&bench, EVENING).contains(&"Saturday clinic".to_string()));
    assert!(!names(&bench, "common").contains(&"Saturday clinic".to_string()));
    let listed = call(
        &bench,
        PERSON,
        Command::Changes,
        json!({ "variant": EVENING }),
    );
    assert_eq!(listed["changes"][0]["file"], file);

    // A file that breaks the model: the write is kept, and the answer says what it broke.
    let dangling = SATURDAY.replace(
        "properties: {name: [\"Saturday clinic\"]}",
        "properties: {name: [\"Saturday clinic\"]}, references: {realisedBy: [sys-nothing]}",
    );
    let broke = write(&bench, PERSON, &file, &dangling).unwrap();
    let failures = broke["check"]["failures"].as_array().unwrap();
    assert!(!failures.is_empty(), "{broke}");
    assert_eq!(failures[0]["target"], MODEL);
    assert!(
        failures[0]["message"]
            .as_str()
            .unwrap()
            .contains("sys-nothing"),
        "{broke}"
    );

    // A file Gulliver cannot make sense of is passed over, and the answer says which and why.
    let skipped = write(&bench, PERSON, &file, "elements: [this is: not: yaml").unwrap();
    let said = skipped["check"]["skipped"][0].as_str().unwrap();
    assert!(said.contains("0002-saturday.model.yaml"), "{skipped}");
    assert!(!names(&bench, EVENING).contains(&"Saturday clinic".to_string()));
    // A file that takes away what is not there is read, and the check says so.
    let nothing_to_take =
        "id: corner-clinic\nschemas:\n  - default:@phase\nretract:\n  - nothing-there\n";
    let taken = write(&bench, PERSON, &file, nothing_to_take).unwrap();
    let said = taken["check"]["failures"][0]["message"].as_str().unwrap();
    assert!(said.contains("matches nothing"), "{taken}");
    // Mended by writing the file again.
    let mended = write(&bench, PERSON, &file, SATURDAY).unwrap();
    assert_eq!(mended["check"]["skipped"], json!([]));
    assert_eq!(mended["check"]["failures"], json!([]));
    // Were the variant not readable at all, a write would say why, and not fail.
    let unreadable = Checked::after_a_write(Err(Error::Project("why".into()))).unwrap();
    assert_eq!(unreadable.unreadable.as_deref(), Some("why"));
    assert!(Checked::after_a_write(Err(Error::Internal("why".into()))).is_err());

    // Writing with no variant named goes into `draft`, which need not be there yet; a text
    // goes in the variant's texts, and its links are part of the check.
    let draft = format!("changes/{PERSON}/draft/texts/note.md");
    let note = write(
        &bench,
        PERSON,
        &draft,
        "A [thing](@corner-clinic#nothing).\n",
    )
    .unwrap();
    assert_eq!(note["variant"], "draft");
    assert_eq!(note["check"]["texts"][0]["line"], 1);
    assert!(project.join(&draft).is_file());
}

#[test]
fn anything_in_the_project_is_read_but_not_another_persons_changes() {
    let (bench, project) = worked_on("agent-read");
    call(
        &bench,
        BEN,
        Command::NewVariant,
        json!({ "name": "bens", "about": "Ben's own." }),
    );
    let text = |file: &str| {
        read(&bench, PERSON, file).unwrap()["text"]
            .as_str()
            .unwrap()
            .to_string()
    };

    // Common's files, the project's own, and the person's changes.
    assert!(text("models/operations.model.yaml").contains("svc-day-surgery"));
    assert!(text("bench.yaml").contains("Corner Clinic"));
    let mine = format!("changes/{PERSON}/{EVENING}/0001-add-element-svc-evening.model.yaml");
    assert!(text(&mine).contains("svc-evening"));
    // A file of the library in a repository Gulliver fetched, named as `library` names it.
    let library = call(&bench, PERSON, Command::Library, Value::Null);
    let schema = library["ids"][0]["files"][0].as_str().unwrap();
    assert!(
        schema.starts_with("phase@v0.13.0:schemas/core/"),
        "{schema}"
    );
    assert!(text(schema).contains("classes:"));

    // Another person's unshared changes are theirs; shared, anyone reads them.
    let bens = format!("changes/{BEN}/bens/variant.yaml");
    assert!(project.join(&bens).is_file());
    let refused = read(&bench, PERSON, &bens).unwrap_err();
    assert!(matches!(refused, Error::NotAllowed(_)), "{refused:?}");
    assert!(read(&bench, BEN, &bens).is_ok());
    call(
        &bench,
        PERSON,
        Command::Share,
        json!({ "variant": EVENING }),
    );
    let shared = format!("variants/{EVENING}/0001-add-element-svc-evening.model.yaml");
    assert!(read(&bench, BEN, &shared).is_ok());

    // Outside the project, and not of its library: refused. Not there: said so.
    let beside = project.parent().unwrap().join("agent-read-secret.txt");
    std::fs::write(&beside, "secret").unwrap();
    for file in ["../agent-read-secret.txt", beside.to_str().unwrap()] {
        let refused = read(&bench, PERSON, file).unwrap_err();
        assert!(
            matches!(refused, Error::NotAllowed(_)),
            "{file}: {refused:?}"
        );
    }
    assert!(matches!(
        read(&bench, PERSON, "models/nothing.yaml"),
        Err(Error::NotFound(_))
    ));
    assert!(matches!(
        read(&bench, PERSON, "models"),
        Err(Error::Invalid(_))
    ));
}

#[test]
fn a_question_is_asked_in_sparql_of_any_version() {
    let (bench, _) = worked_on("agent-query");
    let ask = |variant: &str, query: &str, limit: Option<usize>| {
        let ask = json!({ "target": MODEL, "variant": variant, "query": query, "limit": limit });
        bench.call(PERSON, Command::Query, &ask)
    };
    let services = "SELECT ?n WHERE { ?s a default:Service ; default:name ?n } ORDER BY ?n";
    let rows = |variant: &str| -> Value { ask(variant, services, None).unwrap()["found"].clone() };

    assert_eq!(
        rows("common"),
        json!({ "kind": "rows", "variables": ["n"], "left_out": 0,
                "rows": [["Daytime surgery"], ["Repeat prescriptions"]] })
    );
    // A variant is asked as it stands, with its changes.
    let evening = rows(EVENING);
    assert_eq!(evening["rows"].as_array().unwrap().len(), 3);
    assert_eq!(evening["rows"][1], json!(["Evening clinic"]));
    // No more rows than the limit, and how many were left out.
    let limited = ask(EVENING, services, Some(1)).unwrap();
    assert_eq!(limited["found"]["rows"], json!([["Daytime surgery"]]));
    assert_eq!(limited["found"]["left_out"], 2);

    // An ASK is answered yes or no.
    let holds = |query: &str| ask("common", query, None).unwrap()["found"].clone();
    assert_eq!(
        holds("ASK { :svc-day-surgery a default:Service }"),
        json!({ "kind": "answer", "holds": true })
    );
    assert_eq!(
        holds("ASK { :svc-evening a default:Service }"),
        json!({ "kind": "answer", "holds": false })
    );

    // A name that occurs nowhere is warned of, and the answer is still given.
    let misspelt = ask("common", "SELECT ?s WHERE { ?s a default:Servise }", None).unwrap();
    assert_eq!(misspelt["found"]["rows"], json!([]));
    assert!(
        misspelt["warnings"][0]
            .as_str()
            .unwrap()
            .contains("Servise"),
        "{misspelt}"
    );
    // A query that is not SPARQL is the caller's to mend.
    let wrong = ask("common", "SELECT WHERE", None).unwrap_err();
    assert!(matches!(wrong, Error::Invalid(_)), "{wrong:?}");
    let nothing = json!({ "target": "model:@nothing", "query": services });
    assert!(matches!(
        bench.call(PERSON, Command::Query, &nothing),
        Err(Error::NotFound(_))
    ));
}

#[test]
fn a_schema_is_said_whole_from_what_gulliver_reads() {
    let bench = Bench::open(&demo()).unwrap();
    let digest = |ask: Value| call(&bench, PERSON, Command::Digest, ask);
    let whole = digest(json!({ "target": SCHEMA }));
    let markdown = whole["markdown"].as_str().unwrap();

    // Every class of the schema is there, under its package, with what it is for.
    let contents = call(
        &bench,
        PERSON,
        Command::Contents,
        json!({ "target": SCHEMA }),
    );
    let packages = contents["packages"].as_array().unwrap();
    let mut classes = 0;
    for package in packages {
        let heading = format!("\n## {} (", package["name"].as_str().unwrap());
        assert!(markdown.contains(&heading), "{heading}");
        for class in package["things"].as_array().unwrap() {
            classes += 1;
            let line = format!("\n- **{}**", class["name"].as_str().unwrap());
            assert!(markdown.contains(&line), "{line}");
        }
    }
    assert_eq!(whole["classes"], classes);
    assert!(markdown.starts_with(&format!("# Schema phase: {classes} classes\n")));
    assert!(markdown.contains(
        "- **Service** (a kind of Element): Something provided to a population on agreed terms.\n"
    ));
    assert!(markdown.contains("    - serves: Population (A population the service is for.)\n"));

    // One package of it, and the names alone.
    let one = digest(json!({ "target": SCHEMA, "package": "Operations" }));
    assert_eq!(one["classes"], 4);
    assert!(!one["markdown"].as_str().unwrap().contains("## Control"));
    let names = digest(json!({ "target": SCHEMA, "package": "Operations", "detail": "names" }));
    assert!(
        names["markdown"]
            .as_str()
            .unwrap()
            .ends_with("\n## Operations (4)\n\nProcess, Service, Staff, System\n")
    );

    // A class a variant adds is in the variant's digest, and not in common's.
    let (bench, _) = worked_on("agent-digest");
    let clinic = json!({ "do": "add-class", "name": "Clinic", "extends": ["Service"] });
    let ask = json!({ "target": SCHEMA, "variant": EVENING, "change": clinic });
    call(&bench, PERSON, Command::Change, ask);
    let in_variant = call(
        &bench,
        PERSON,
        Command::Digest,
        json!({ "target": SCHEMA, "variant": EVENING }),
    );
    assert!(
        in_variant["markdown"]
            .as_str()
            .unwrap()
            .contains("- **Clinic** (a kind of Service)")
    );
    let in_common = call(&bench, PERSON, Command::Digest, json!({ "target": SCHEMA }));
    assert!(
        !in_common["markdown"]
            .as_str()
            .unwrap()
            .contains("**Clinic**")
    );

    // A model has no classes of its own; a package that is not there is said so.
    let model = bench.call(PERSON, Command::Digest, &json!({ "target": MODEL }));
    assert!(matches!(model, Err(Error::Invalid(_))));
    let nowhere = bench.call(
        PERSON,
        Command::Digest,
        &json!({ "target": SCHEMA, "package": "Nowhere" }),
    );
    assert!(
        matches!(&nowhere, Err(Error::NotFound(why)) if why.contains("Operations")),
        "{nowhere:?}"
    );
}

#[test]
fn a_version_is_checked_whole_or_one_target_of_it() {
    let (bench, _) = worked_on("agent-check");
    let check = |ask: Value| call(&bench, PERSON, Command::Check, ask);
    let nothing_wrong =
        json!({ "failures": [], "texts": [], "views": [], "skipped": [], "unreadable": null });
    assert_eq!(check(Value::Null), nothing_wrong);
    assert_eq!(check(json!({ "variant": EVENING })), nothing_wrong);

    // A service written by hand that rests on a system that is not there.
    let file = format!("changes/{PERSON}/{EVENING}/0002-saturday.model.yaml");
    let dangling = SATURDAY.replace("]}}", "]}, references: {realisedBy: [sys-nothing]}}");
    write(&bench, PERSON, &file, &dangling).unwrap();
    let found = check(json!({ "variant": EVENING }));
    let failures = found["failures"].as_array().unwrap();
    assert!(!failures.is_empty());
    assert!(failures.iter().all(|failure| failure["target"] == MODEL));
    assert_eq!(
        check(json!({ "variant": EVENING, "target": MODEL }))["failures"],
        found["failures"]
    );
    // The schema is sound, and so is common.
    assert_eq!(
        check(json!({ "variant": EVENING, "target": SCHEMA })),
        nothing_wrong
    );
    assert_eq!(check(Value::Null), nothing_wrong);
    let nowhere = bench.call(
        PERSON,
        Command::Check,
        &json!({ "target": "model:@nothing" }),
    );
    assert!(matches!(nowhere, Err(Error::NotFound(_))));
}

#[test]
fn the_skills_are_listed_and_a_project_may_add_its_own() {
    let project = copy("agent-skills");
    let folder = project.join("skills");
    std::fs::create_dir_all(&folder).unwrap();
    let ours =
        "---\ntitle: Our rules\nabout: What this project asks of a model.\n---\nName the owner.\n";
    std::fs::write(folder.join("our-rules.md"), ours).unwrap();
    let bench = Bench::open(&project).unwrap();

    let listed = call(&bench, PERSON, Command::Skill, Value::Null);
    let names: Vec<&str> = listed["topics"]
        .as_array()
        .unwrap()
        .iter()
        .map(|skill| skill["name"].as_str().unwrap())
        .collect();
    assert_eq!(
        names,
        [
            "working-in-a-variant",
            "querying",
            "making-a-view",
            "reading-a-check",
            "the-schema-loop",
            "our-rules"
        ]
    );
    for skill in listed["topics"].as_array().unwrap() {
        assert!(!skill["about"].as_str().unwrap().is_empty(), "{skill}");
    }
    let querying = call(
        &bench,
        PERSON,
        Command::Skill,
        json!({ "name": "querying" }),
    );
    assert_eq!(querying["title"], "Querying");
    assert!(querying["body"].as_str().unwrap().contains("default:"));
    let own = call(
        &bench,
        PERSON,
        Command::Skill,
        json!({ "name": "our-rules" }),
    );
    assert_eq!(
        (&own["projects"], &own["body"]),
        (&json!(true), &json!("Name the owner."))
    );
    let missing = bench.call(PERSON, Command::Skill, &json!({ "name": "flying" }));
    assert!(matches!(&missing, Err(Error::NotFound(why)) if why.contains("querying")));
}

#[test]
fn a_skill_names_only_commands_there_are() {
    let bench = Bench::open(&demo()).unwrap();
    let commands: Vec<String> = Command::ALL.iter().map(Command::to_string).collect();
    // Words in backticks that are not commands: arguments, operations, names and the like.
    let other = [
        "svc-evening",
        "skipped",
        "draft",
        "put-back",
        "unlink",
        "unreadable",
        "failures",
        "texts",
        "target",
        "message",
        "things",
        "limit",
        "common",
        "text",
        "select",
        "around",
        "rows",
        "selected",
        "table",
        "title",
        "prompt",
        "about",
        "name",
        "replaced",
        "variant",
    ];
    let listed = call(&bench, PERSON, Command::Skill, Value::Null);
    for skill in listed["topics"].as_array().unwrap() {
        let name = skill["name"].as_str().unwrap();
        let body = call(&bench, PERSON, Command::Skill, json!({ "name": name }));
        let body = body["body"].as_str().unwrap().to_string();
        let prose: String = body.split("```").step_by(2).collect();
        for word in prose.split('`').skip(1).step_by(2) {
            let plain = word.chars().all(|c| c.is_ascii_lowercase() || c == '-');
            let known = commands.iter().any(|command| command == word)
                || other.contains(&word)
                || listed["topics"]
                    .as_array()
                    .unwrap()
                    .iter()
                    .any(|skill| skill["name"] == word);
            assert!(
                !plain || known,
                "the skill {name} names `{word}`, which is no command"
            );
        }
    }
}

#[test]
fn only_what_stays_in_the_project_is_for_an_agent() {
    let beyond: Vec<Command> = Command::ALL
        .iter()
        .copied()
        .filter(|command| command.reach() == Reach::Machine)
        .collect();
    assert_eq!(
        beyond,
        [
            Command::Open,
            Command::Survey,
            Command::NewProject,
            Command::Reveal,
            Command::Ask,
            Command::Asked
        ]
    );
    // The table says so of each command.
    let bench = Bench::open(&demo()).unwrap();
    let table = call(&bench, PERSON, Command::Commands, Value::Null);
    let reach = |name: &str| -> Value {
        let rows = table.as_array().unwrap().iter();
        rows.clone().find(|row| row["name"] == name).unwrap()["reach"].clone()
    };
    assert_eq!(
        (reach("open"), reach("write-file")),
        (json!("machine"), json!("project"))
    );
    let _ = Path::new("");
}
